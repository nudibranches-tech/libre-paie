//! Annuaire des utilisateurs : identité OIDC (`iss`, `sub`) → utilisateur de libre-paie, avec
//! son état (actif ou désactivé) et ses habilitations.
//!
//! Un trait, relu **à chaque requête** : une désactivation ou un changement de rôle prend effet
//! immédiatement. Aujourd'hui : [`AnnuaireMemoire`], chargé d'un fichier TOML
//! ([`AnnuaireMemoire::depuis_toml`]). Avec le stockage PostgreSQL, une implémentation PostgreSQL lira les tables
//! `utilisateur`, `appartenance` et `mandat` (voir le README, « Branchement sur paie-stockage »).

use std::collections::BTreeSet;
use std::fmt;
use std::sync::RwLock;

use paie_types::CabinetId;
use serde::Deserialize;
use snafu::Snafu;

use super::autorisation::{Habilitation, UtilisateurId};
use super::transport::Futur;

/// Utilisateur de libre-paie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Utilisateur {
    /// Identifiant interne.
    pub(crate) id: UtilisateurId,
    /// Nom affiché.
    pub(crate) nom: String,
    /// Faux : désactivé, toute session est refusée.
    pub(crate) actif: bool,
    /// Habilitations (rôles et rattachements).
    pub(crate) habilitations: Vec<Habilitation>,
}

/// Erreur de l'annuaire.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub(crate) enum ErreurAnnuaire {
    /// L'annuaire ne répond pas.
    #[snafu(display("annuaire indisponible"))]
    Indisponible,
    /// Fichier d'annuaire invalide.
    #[snafu(display("annuaire invalide : {raison}"))]
    Invalide {
        /// Raison.
        raison: String,
    },
}

/// Annuaire.
pub(crate) trait Annuaire: Send + Sync + fmt::Debug + 'static {
    /// Utilisateur rattaché à l'identité OIDC (`emetteur`, `sujet`), s'il existe.
    fn par_identite<'a>(
        &'a self,
        emetteur: &'a str,
        sujet: &'a str,
    ) -> Futur<'a, Result<Option<Utilisateur>, ErreurAnnuaire>>;

    /// Utilisateur d'identifiant `id`, s'il existe.
    fn par_id<'a>(
        &'a self,
        id: &'a UtilisateurId,
    ) -> Futur<'a, Result<Option<Utilisateur>, ErreurAnnuaire>>;
}

#[derive(Debug, Clone)]
struct Entree {
    emetteur: String,
    sujet: String,
    utilisateur: Utilisateur,
}

/// Annuaire en mémoire.
#[derive(Debug, Default)]
pub(crate) struct AnnuaireMemoire {
    entrees: RwLock<Vec<Entree>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierAnnuaire {
    #[serde(default)]
    utilisateur: Vec<FichierUtilisateur>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierUtilisateur {
    id: String,
    emetteur: String,
    sujet: String,
    nom: String,
    actif: bool,
    habilitation: Vec<FichierHabilitation>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierHabilitation {
    role: String,
    cabinet: String,
    #[serde(default)]
    dossier: Option<String>,
    #[serde(default)]
    salarie: Option<String>,
    #[serde(default)]
    equipe: Option<Vec<String>>,
}

/// Lit un identifiant de cabinet sous forme d'UUID (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`).
pub(crate) fn cabinet_depuis_uuid(v: &str) -> Option<CabinetId> {
    let tirets = [8_usize, 13, 18, 23];
    if v.len() != 36
        || v.char_indices()
            .any(|(i, c)| (c == '-') != tirets.contains(&i))
    {
        return None;
    }
    let hex: String = v.chars().filter(|c| *c != '-').collect();
    let mut octets = [0_u8; 16];
    for (o, paire) in octets.iter_mut().zip(hex.as_bytes().chunks(2)) {
        let s = std::str::from_utf8(paire).ok()?;
        if !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return None;
        }
        *o = u8::from_str_radix(s, 16).ok()?;
    }
    Some(CabinetId::depuis_octets(octets))
}

fn invalide(raison: impl Into<String>) -> ErreurAnnuaire {
    ErreurAnnuaire::Invalide {
        raison: raison.into(),
    }
}

fn code(v: Option<String>, quoi: &str, id: &str) -> Result<String, ErreurAnnuaire> {
    let v = v.ok_or_else(|| invalide(format!("{id} : {quoi} manquant")))?;
    if v.is_empty() || v.len() > 64 || v.chars().any(|c| c.is_control() || c == '/') {
        return Err(invalide(format!("{id} : {quoi} mal formé")));
    }
    Ok(v)
}

fn habilitation(h: FichierHabilitation, id: &str) -> Result<Habilitation, ErreurAnnuaire> {
    let cabinet = cabinet_depuis_uuid(&h.cabinet)
        .ok_or_else(|| invalide(format!("{id} : cabinet n'est pas un UUID en minuscules")))?;
    let superflu = |c: bool, quoi: &str| {
        if c {
            Err(invalide(format!(
                "{id} : {quoi} superflu pour le rôle {}",
                h.role
            )))
        } else {
            Ok(())
        }
    };
    match h.role.as_str() {
        "responsable" | "gestionnaire" => {
            superflu(
                h.dossier.is_some() || h.salarie.is_some() || h.equipe.is_some(),
                "rattachement",
            )?;
            Ok(if h.role == "responsable" {
                Habilitation::Responsable { cabinet }
            } else {
                Habilitation::Gestionnaire { cabinet }
            })
        }
        "employeur" => {
            superflu(
                h.salarie.is_some() || h.equipe.is_some(),
                "salarié ou équipe",
            )?;
            Ok(Habilitation::Employeur {
                cabinet,
                dossier: code(h.dossier, "dossier", id)?,
            })
        }
        "salarie" => {
            superflu(h.equipe.is_some(), "équipe")?;
            Ok(Habilitation::Salarie {
                cabinet,
                dossier: code(h.dossier, "dossier", id)?,
                salarie: code(h.salarie, "salarie", id)?,
            })
        }
        "manager" => {
            superflu(h.salarie.is_some(), "salarié")?;
            let equipe = h
                .equipe
                .ok_or_else(|| invalide(format!("{id} : équipe manquante")))?
                .into_iter()
                .map(|s| code(Some(s), "membre d'équipe", id))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Habilitation::Manager {
                cabinet,
                dossier: code(h.dossier, "dossier", id)?,
                equipe,
            })
        }
        autre => Err(invalide(format!("{id} : rôle inconnu « {autre} »"))),
    }
}

impl AnnuaireMemoire {
    /// Annuaire vide.
    pub(crate) fn vide() -> Self {
        Self::default()
    }

    /// Ajoute (ou remplace) l'utilisateur rattaché à (`emetteur`, `sujet`).
    pub(crate) fn inscrire(&self, emetteur: &str, sujet: &str, utilisateur: Utilisateur) {
        if let Ok(mut e) = self.entrees.write() {
            e.retain(|x| {
                x.utilisateur.id != utilisateur.id && !(x.emetteur == emetteur && x.sujet == sujet)
            });
            e.push(Entree {
                emetteur: emetteur.to_owned(),
                sujet: sujet.to_owned(),
                utilisateur,
            });
        }
    }

    /// Lit un annuaire TOML (champs inconnus refusés). Refuse : identifiant ou identité en
    /// double, utilisateur sans habilitation, habilitations de plusieurs cabinets.
    pub(crate) fn depuis_toml(texte: &str) -> Result<Self, ErreurAnnuaire> {
        let f: FichierAnnuaire =
            toml::from_str(texte).map_err(|e| invalide(format!("TOML : {}", e.message())))?;
        let annuaire = Self::vide();
        let (mut ids, mut identites) = (BTreeSet::new(), BTreeSet::new());
        for u in f.utilisateur {
            let id = UtilisateurId::nouveau(&u.id)
                .ok_or_else(|| invalide(format!("identifiant mal formé : {:?}", u.id)))?;
            if !ids.insert(id.clone()) {
                return Err(invalide(format!("identifiant en double : {}", u.id)));
            }
            if u.emetteur.is_empty()
                || u.sujet.is_empty()
                || u.sujet.len() > super::bornes::IDENTIFIANT_MAX
            {
                return Err(invalide(format!("{} : émetteur ou sujet vide", u.id)));
            }
            if !identites.insert((u.emetteur.clone(), u.sujet.clone())) {
                return Err(invalide(format!("{} : identité OIDC en double", u.id)));
            }
            if u.nom.is_empty() || u.nom.len() > super::bornes::NOM_MAX {
                return Err(invalide(format!("{} : nom vide ou trop long", u.id)));
            }
            let habilitations = u
                .habilitation
                .into_iter()
                .map(|h| habilitation(h, &u.id))
                .collect::<Result<Vec<_>, _>>()?;
            let cabinets: BTreeSet<_> = habilitations.iter().map(Habilitation::cabinet).collect();
            if cabinets.len() != 1 {
                return Err(invalide(format!(
                    "{} : un utilisateur a des habilitations dans un et un seul cabinet",
                    u.id
                )));
            }
            annuaire.inscrire(
                &u.emetteur,
                &u.sujet,
                Utilisateur {
                    id,
                    nom: u.nom,
                    actif: u.actif,
                    habilitations,
                },
            );
        }
        Ok(annuaire)
    }

    fn chercher(&self, f: impl Fn(&Entree) -> bool) -> Result<Option<Utilisateur>, ErreurAnnuaire> {
        let e = self
            .entrees
            .read()
            .map_err(|_| ErreurAnnuaire::Indisponible)?;
        Ok(e.iter().find(|x| f(x)).map(|x| x.utilisateur.clone()))
    }
}

impl Annuaire for AnnuaireMemoire {
    fn par_identite<'a>(
        &'a self,
        emetteur: &'a str,
        sujet: &'a str,
    ) -> Futur<'a, Result<Option<Utilisateur>, ErreurAnnuaire>> {
        Box::pin(async move { self.chercher(|x| x.emetteur == emetteur && x.sujet == sujet) })
    }

    fn par_id<'a>(
        &'a self,
        id: &'a UtilisateurId,
    ) -> Futur<'a, Result<Option<Utilisateur>, ErreurAnnuaire>> {
        Box::pin(async move { self.chercher(|x| &x.utilisateur.id == id) })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    const BON: &str = r#"
[[utilisateur]]
id = "u-gest"
emetteur = "https://idp.example/emetteur"
sujet = "sujet-1"
nom = "G. Test (fictif)"
actif = true
[[utilisateur.habilitation]]
role = "gestionnaire"
cabinet = "0d0d0d0d-0d0d-0d0d-0d0d-0d0d0d0d0d0d"

[[utilisateur]]
id = "u-sal"
emetteur = "https://idp.example/emetteur"
sujet = "sujet-2"
nom = "S. Test (fictif)"
actif = false
[[utilisateur.habilitation]]
role = "salarie"
cabinet = "0d0d0d0d-0d0d-0d0d-0d0d-0d0d0d0d0d0d"
dossier = "alpha"
salarie = "a-0007"
"#;

    #[tokio::test]
    async fn lecture_et_recherche() {
        let a = AnnuaireMemoire::depuis_toml(BON).unwrap();
        let u = a
            .par_identite("https://idp.example/emetteur", "sujet-1")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(u.id.as_str(), "u-gest");
        assert!(
            a.par_identite("https://autre.example/emetteur", "sujet-1")
                .await
                .unwrap()
                .is_none(),
            "même sujet, autre émetteur"
        );
        assert!(
            !a.par_id(&UtilisateurId::nouveau("u-sal").unwrap())
                .await
                .unwrap()
                .unwrap()
                .actif
        );
        assert_eq!(
            cabinet_depuis_uuid("0d0d0d0d-0d0d-0d0d-0d0d-0d0d0d0d0d0d"),
            Some(CabinetId::depuis_octets([0x0d; 16]))
        );
    }

    #[test]
    fn fichiers_invalides_refuses() {
        let mutations = [
            ("role = \"gestionnaire\"", "role = \"admin\""),
            ("actif = true", "actif = true\nadmin = true"),
            ("id = \"u-sal\"", "id = \"u-gest\""),
            ("sujet = \"sujet-2\"", "sujet = \"sujet-1\""),
            (
                "0d0d0d0d-0d0d-0d0d-0d0d-0d0d0d0d0d0d\"\n\n",
                "0D0D0D0D-0D0D-0D0D-0D0D-0D0D0D0D0D0D\"\n\n",
            ),
            ("dossier = \"alpha\"\n", ""),
            (
                "role = \"gestionnaire\"\n",
                "role = \"gestionnaire\"\ndossier = \"alpha\"\n",
            ),
            ("nom = \"G. Test (fictif)\"", "nom = \"\""),
            (
                "role = \"gestionnaire\"\ncabinet = \"0d0d0d0d-0d0d-0d0d-0d0d-0d0d0d0d0d0d\"",
                "role = \"gestionnaire\"\ncabinet = \"0d0d0d0d-0d0d-0d0d-0d0d-0d0d0d0d0d0d\"\n[[utilisateur.habilitation]]\nrole = \"responsable\"\ncabinet = \"0e0e0e0e-0e0e-0e0e-0e0e-0e0e0e0e0e0e\"",
            ),
        ];
        for (de, vers) in mutations {
            assert!(BON.contains(de), "{de}");
            let t = BON.replacen(de, vers, 1);
            assert!(
                AnnuaireMemoire::depuis_toml(&t).is_err(),
                "accepté à tort : {vers}"
            );
        }
    }

    #[test]
    fn longueur_du_nom_bornee() {
        let nom = |n: usize| BON.replacen("G. Test (fictif)", &"x".repeat(n), 1);
        assert!(AnnuaireMemoire::depuis_toml(&nom(crate::serveur::auth::bornes::NOM_MAX)).is_ok());
        assert!(
            AnnuaireMemoire::depuis_toml(&nom(crate::serveur::auth::bornes::NOM_MAX + 1)).is_err()
        );
    }

    /// Réinscrire un utilisateur sous une nouvelle identité retire l'ancienne.
    #[tokio::test]
    async fn reinscription_remplace_l_identite() {
        let a = AnnuaireMemoire::depuis_toml(BON).unwrap();
        let mut u = a
            .par_identite("https://idp.example/emetteur", "sujet-1")
            .await
            .unwrap()
            .unwrap();
        u.nom = "Renommé (fictif)".to_owned();
        a.inscrire("https://idp.example/emetteur", "sujet-9", u);
        assert!(
            a.par_identite("https://idp.example/emetteur", "sujet-1")
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            a.par_identite("https://idp.example/emetteur", "sujet-9")
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            a.par_identite("https://idp.example/emetteur", "sujet-2")
                .await
                .unwrap()
                .is_some(),
            "contrôle positif"
        );
    }

    /// Un rattachement superflu pour le rôle est refusé (chaque champ, isolément).
    #[test]
    fn rattachements_superflus_refuses() {
        let employeur = |extra: &str| {
            format!(
                "[[utilisateur]]\nid = \"u-emp\"\nemetteur = \"https://idp.example/emetteur\"\nsujet = \"s\"\nnom = \"E (fictif)\"\nactif = true\n[[utilisateur.habilitation]]\nrole = \"employeur\"\ncabinet = \"0d0d0d0d-0d0d-0d0d-0d0d-0d0d0d0d0d0d\"\ndossier = \"alpha\"\n{extra}"
            )
        };
        assert!(
            AnnuaireMemoire::depuis_toml(&employeur("")).is_ok(),
            "contrôle positif"
        );
        for extra in ["salarie = \"a-1\"\n", "equipe = [\"a-1\"]\n"] {
            assert!(
                AnnuaireMemoire::depuis_toml(&employeur(extra)).is_err(),
                "{extra}"
            );
        }
        let gestionnaire = |extra: &str| {
            employeur(extra)
                .replace("role = \"employeur\"", "role = \"gestionnaire\"")
                .replace("dossier = \"alpha\"\n", "")
        };
        for (role, attendu) in [
            (
                "gestionnaire",
                Habilitation::Gestionnaire {
                    cabinet: CabinetId::depuis_octets([0x0d; 16]),
                },
            ),
            (
                "responsable",
                Habilitation::Responsable {
                    cabinet: CabinetId::depuis_octets([0x0d; 16]),
                },
            ),
        ] {
            let t = gestionnaire("").replace("\"gestionnaire\"", &format!("\"{role}\""));
            let a = AnnuaireMemoire::depuis_toml(&t).unwrap();
            let u = a.chercher(|_| true).unwrap().unwrap();
            assert_eq!(u.habilitations, vec![attendu], "{role}");
        }
        for extra in [
            "dossier = \"beta\"\n",
            "salarie = \"a-1\"\n",
            "equipe = [\"a-1\"]\n",
        ] {
            assert!(
                AnnuaireMemoire::depuis_toml(&gestionnaire(extra)).is_err(),
                "{extra}"
            );
        }
    }
}
