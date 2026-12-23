//! L'explication rendue à l'écran, et sa version déterministe (gabarit par ligne), toujours
//! disponible : le produit fonctionne IA éteinte.

use crate::entree::{BulletinPseudonymise, Ligne};
use crate::garde::Rejet;

/// Mention affichée sur tout texte généré.
pub const MENTION_IA: &str =
    "Texte généré par une IA locale, les montants font foi sur le bulletin.";

/// Mention affichée sur l'explication déterministe.
pub const MENTION_SANS_IA: &str = "Explication établie par le logiciel à partir des lignes du bulletin et de leurs sources, sans IA.";

/// Pourquoi l'explication générée a été remplacée par l'explication déterministe. Liste fermée,
/// codes stables pour le journal d'audit (jamais de contenu).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotifRepli {
    /// Passerelle injoignable, erreur de transport.
    Transport,
    /// Délai dépassé.
    Delai,
    /// Statut HTTP autre que 200.
    Statut,
    /// Réponse trop grande.
    Taille,
    /// Réponse hors schéma.
    ReponseIllisible,
    /// Modèle annoncé autre que le modèle épinglé.
    ModeleInattendu,
    /// Clé de ligne inconnue, en double, ou ligne sensible citée.
    CleInvalide,
    /// Texte refusé par le garde-fou.
    Garde(Rejet),
    /// Aucune ligne transmissible au modèle.
    RienATransmettre,
    /// Entrée refusée par la pseudonymisation (motif de NIR, d'IBAN ou nom) : rien n'est transmis.
    EntreeRefusee,
}

impl MotifRepli {
    /// Code stable.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Transport => "transport",
            Self::Delai => "delai",
            Self::Statut => "statut",
            Self::Taille => "taille",
            Self::ReponseIllisible => "reponse_illisible",
            Self::ModeleInattendu => "modele_inattendu",
            Self::CleInvalide => "cle_invalide",
            Self::Garde(r) => r.code(),
            Self::RienATransmettre => "rien_a_transmettre",
            Self::EntreeRefusee => "entree_refusee",
        }
    }
}

/// Issue de la demande d'explication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Issue {
    /// IA désactivée ou non autorisée pour ce lecteur : explication déterministe.
    SansIa,
    /// Texte généré accepté par le garde-fou.
    Ia {
        /// Modèle annoncé (égal au modèle épinglé).
        modele: String,
        /// Jetons consommés, si la passerelle les annonce.
        jetons: Option<u64>,
    },
    /// Réponse refusée ou absente : explication déterministe.
    Repli(MotifRepli),
}

impl Issue {
    /// Code stable.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::SansIa => "sans_ia",
            Self::Ia { .. } => "ia_acceptee",
            Self::Repli(_) => "repli",
        }
    }
}

/// L'explication d'une ligne.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplicationLigne {
    /// Clé de la ligne.
    pub cle: String,
    /// Libellé imprimé.
    pub libelle: String,
    /// Texte de l'explication.
    pub texte: String,
    /// Texte généré par l'IA (vrai) ou par le gabarit (faux).
    pub generee: bool,
    /// Sources, affichées par le code.
    pub sources: Vec<String>,
}

/// L'explication du bulletin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explication {
    /// Une explication par ligne, dans l'ordre du bulletin.
    pub lignes: Vec<ExplicationLigne>,
    /// Issue.
    pub issue: Issue,
}

impl Explication {
    /// Au moins une ligne a un texte généré : la mention [`MENTION_IA`] doit être affichée.
    #[must_use]
    pub fn contient_texte_genere(&self) -> bool {
        self.lignes.iter().any(|l| l.generee)
    }
}

/// Explication déterministe d'une ligne : ce qui est imprimé, puis la note de calcul.
#[must_use]
pub fn gabarit(l: &Ligne) -> String {
    let mut t = format!("La ligne « {} » ({})", l.libelle, l.section);
    if l.valeurs.is_empty() {
        t.push_str(" n'a pas de valeur ce mois-ci.");
    } else {
        t.push_str(" indique : ");
        let valeurs: Vec<String> = l
            .valeurs
            .iter()
            .map(|v| format!("{} {}", v.intitule.to_lowercase(), v.texte))
            .collect();
        t.push_str(&valeurs.join(" ; "));
        t.push('.');
    }
    if let Some(n) = &l.note {
        t.push_str(" Calcul : ");
        t.push_str(n);
    }
    t
}

fn ligne_gabarit(l: &Ligne) -> ExplicationLigne {
    ExplicationLigne {
        cle: l.cle.clone(),
        libelle: l.libelle.clone(),
        texte: gabarit(l),
        generee: false,
        sources: l.sources.clone(),
    }
}

/// Explication déterministe de tout le bulletin, sans IA.
#[must_use]
pub fn sans_ia(entree: &BulletinPseudonymise, issue: Issue) -> Explication {
    Explication {
        lignes: entree.lignes().iter().map(ligne_gabarit).collect(),
        issue,
    }
}

/// Assemble l'explication : texte généré (déjà vérifié) pour les lignes qui en ont un, gabarit
/// pour les autres (lignes sensibles, lignes omises par le modèle).
pub(crate) fn assembler(
    entree: &BulletinPseudonymise,
    generes: &[(String, String)],
    issue: Issue,
) -> Explication {
    let lignes = entree
        .lignes()
        .iter()
        .map(|l| match generes.iter().find(|(c, _)| *c == l.cle) {
            Some((_, texte)) => ExplicationLigne {
                cle: l.cle.clone(),
                libelle: l.libelle.clone(),
                texte: texte.clone(),
                generee: true,
                sources: l.sources.clone(),
            },
            None => ligne_gabarit(l),
        })
        .collect();
    Explication { lignes, issue }
}
