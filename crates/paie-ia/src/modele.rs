//! Gabarit de prompt versionné, schéma de sortie, lecture stricte de la sortie du modèle, et le
//! port [`LlmBackend`] (ADR-0011 §3 ; ADR-0024).

use std::collections::BTreeSet;
use std::fmt;
use std::future::Future;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::entree::{BulletinPseudonymise, Ligne};
use crate::explication::{Explication, Issue, MotifRepli, assembler, sans_ia};
use crate::garde::{JETON_LIBELLE, TEXTE_MAX, verifier_et_rendre};
use crate::sensibilite::est_sensible;

/// Version du gabarit de prompt et du schéma : toute modification l'incrémente (et périme les
/// relevés d'évaluation, `docs/ia/plan-evaluation.md`).
pub const VERSION_GABARIT: &str = "explication-bulletin/1";

/// Nombre maximal de jetons de sortie demandés.
const JETONS_SORTIE_MAX: u32 = 1 << 12;

/// Consigne du modèle. Elle ne garantit rien : c'est le garde-fou qui garantit.
const CONSIGNE: &str = "\
Tu aides un gestionnaire de paie français. On te donne les lignes d'un bulletin de paie déjà \
calculé par un logiciel. Pour chaque ligne, écris en français simple une ou deux phrases qui \
expliquent à quoi elle correspond et comment lire ses valeurs.

Règles absolues :
- N'écris aucun chiffre, aucun nombre (ni en chiffres ni en lettres), aucune date, aucun nom de mois \
ou de jour, aucun ordinal, aucun pourcentage, aucun symbole ni nom de monnaie.
- Pour citer une valeur de la ligne, écris exactement le jeton {{champ}} d'un champ de CETTE ligne \
(liste « champs ») ; {{libelle}} cite son libellé. Le logiciel remplacera le jeton par la valeur imprimée.
- Ne calcule rien, ne compare pas les montants, ne donne aucun conseil.
- Ne parle jamais de la santé, de la vie personnelle, du comportement, des compétences ou des \
performances du salarié.
- N'invente aucune règle de droit. Si tu ne sais pas, écris que la ligne suit la règle citée dans ses sources.
- Réponds uniquement par un objet JSON conforme au schéma : une entrée par ligne, avec sa clé.";

/// Sortie brute du modèle : opaque, son seul consommateur est le garde-fou.
struct TexteBrut(String);

impl fmt::Debug for TexteBrut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TexteBrut(…)")
    }
}

impl<'de> Deserialize<'de> for TexteBrut {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d).map(Self)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SortieLigne {
    cle: String,
    texte: TexteBrut,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sortie {
    explications: Vec<SortieLigne>,
}

/// Réponse de la passerelle, déjà extraite du protocole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReponseChat {
    /// Modèle annoncé par la réponse.
    pub modele: String,
    /// Contenu du message de l'assistant (le JSON de sortie).
    pub contenu: String,
    /// Jetons consommés, s'ils sont annoncés.
    pub jetons: Option<u64>,
}

/// Port vers un modèle de langage (ADR-0011 §3). `async fn` native, sans `async_trait`.
pub trait LlmBackend: Send + Sync {
    /// Nom réel du modèle épinglé.
    fn modele(&self) -> &str;

    /// Envoie le corps d'une requête `chat/completions` et rend la réponse.
    fn completer(
        &self,
        corps: Vec<u8>,
    ) -> impl Future<Output = Result<ReponseChat, MotifRepli>> + Send;
}

fn schema(cles: &[&str]) -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["explications"],
        "properties": {
            "explications": {
                "type": "array",
                "maxItems": cles.len(),
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["cle", "texte"],
                    "properties": {
                        "cle": { "type": "string", "enum": cles },
                        "texte": { "type": "string", "maxLength": TEXTE_MAX, "x-lp-type": "texte-a-jetons" }
                    }
                }
            }
        }
    })
}

fn ligne_du_prompt(l: &Ligne) -> Value {
    let mut champs: Vec<Value> = l
        .valeurs
        .iter()
        .map(|v| json!({ "jeton": format!("{{{{{}}}}}", v.champ), "intitule": v.intitule, "valeur": v.texte }))
        .collect();
    champs.push(json!({ "jeton": format!("{{{{{JETON_LIBELLE}}}}}"), "intitule": "libellé" }));
    json!({
        "cle": l.cle,
        "section": l.section,
        "libelle": l.libelle,
        "champs": champs,
        "note_de_calcul": l.note,
    })
}

/// Corps de la requête `chat/completions` : température nulle, graine fixe, sortie bornée et
/// contrainte par schéma, aucun outil, sel de cache propre au dossier.
pub(crate) fn corps(modele: &str, lignes: &[&Ligne], sel: &str) -> Vec<u8> {
    let cles: Vec<&str> = lignes.iter().map(|l| l.cle.as_str()).collect();
    let entree: Vec<Value> = lignes.iter().map(|l| ligne_du_prompt(l)).collect();
    let utilisateur = json!({ "lignes": entree }).to_string();
    json!({
        "model": modele,
        "messages": [
            { "role": "system", "content": CONSIGNE },
            { "role": "user", "content": utilisateur }
        ],
        "temperature": 0,
        "seed": 0,
        "max_tokens": JETONS_SORTIE_MAX,
        "stream": false,
        "response_format": {
            "type": "json_schema",
            "json_schema": { "name": "explication_bulletin", "strict": true, "schema": schema(&cles) }
        },
        "cache_salt": sel,
    })
    .to_string()
    .into_bytes()
}

/// Lit la sortie et applique le garde-fou à chaque texte. Toute faute rejette **toute** la
/// réponse.
pub(crate) fn verifier(
    contenu: &str,
    transmises: &[&Ligne],
) -> Result<Vec<(String, String)>, MotifRepli> {
    let sortie: Sortie = serde_json::from_str(contenu).map_err(|_| MotifRepli::ReponseIllisible)?;
    if sortie.explications.len() > transmises.len() {
        return Err(MotifRepli::CleInvalide);
    }
    let mut vues = BTreeSet::new();
    let mut generes = Vec::new();
    for s in sortie.explications {
        let l = transmises
            .iter()
            .find(|l| l.cle == s.cle)
            .ok_or(MotifRepli::CleInvalide)?;
        if !vues.insert(s.cle.clone()) {
            return Err(MotifRepli::CleInvalide);
        }
        let rendu = verifier_et_rendre(&s.texte.0, l).map_err(MotifRepli::Garde)?;
        generes.push((s.cle, rendu));
    }
    Ok(generes)
}

/// Explique le bulletin avec le modèle de `backend`, sous garde-fou. Ne transmet rien si
/// l'entrée porte un refus de pseudonymisation, puis que les lignes non sensibles ; au moindre défaut, rend l'explication déterministe avec le motif du repli.
pub async fn expliquer<B: LlmBackend>(
    backend: &B,
    entree: &BulletinPseudonymise,
    sel: &str,
) -> Explication {
    if entree.refus().is_some() {
        return sans_ia(entree, Issue::Repli(MotifRepli::EntreeRefusee));
    }
    let transmises: Vec<&Ligne> = entree
        .lignes()
        .iter()
        .filter(|l| !est_sensible(l))
        .collect();
    if transmises.is_empty() {
        return sans_ia(entree, Issue::Repli(MotifRepli::RienATransmettre));
    }
    let corps = corps(backend.modele(), &transmises, sel);
    let reponse = match backend.completer(corps).await {
        Ok(r) => r,
        Err(m) => return sans_ia(entree, Issue::Repli(m)),
    };
    if reponse.modele != backend.modele() {
        return sans_ia(entree, Issue::Repli(MotifRepli::ModeleInattendu));
    }
    match verifier(&reponse.contenu, &transmises) {
        Ok(generes) => assembler(
            entree,
            &generes,
            Issue::Ia {
                modele: reponse.modele,
                jetons: reponse.jetons,
            },
        ),
        Err(m) => sans_ia(entree, Issue::Repli(m)),
    }
}
