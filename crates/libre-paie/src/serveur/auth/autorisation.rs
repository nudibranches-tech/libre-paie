//! Autorisations : fonction **pure** de (habilitations, action) vers un cabinet ou un refus.
//!
//! Les habilitations viennent de l'annuaire de libre-paie (la base, avec le stockage PostgreSQL), jamais du jeton.
//! Échec fermé : une action qu'aucune habilitation n'accorde explicitement est refusée.
//!
//! | Rôle | Accordé |
//! |---|---|
//! | Responsable, Gestionnaire (cabinet) | tous les écrans des dossiers du cabinet (le mandat est vérifié par le dépôt, puis par la RLS), création et saisie des dossiers, établissements et salariés, confirmation de la saisie, lancement du calcul, DSN d'essai, congés : lecture, saisie pour le compte du salarié, décision du gestionnaire, annulation |
//! | Employeur (dossier) | lecture de son dossier : dossier, variables, contrôle, fiches, bulletins, congés ; décision de l'employeur sur une demande de congé |
//! | Salarié | lecture de **ses** bulletins et de **ses** congés, demande et annulation de **ses** congés |
//! | Manager (dossier, équipe) | congés de son équipe : lecture et décision du manager |

use paie_types::CabinetId;

/// Identifiant interne d'un utilisateur de libre-paie.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct UtilisateurId(String);

impl UtilisateurId {
    /// Identifiant : 1 à 64 caractères parmi `a-z`, `0-9`, `-` et `_`.
    pub(crate) fn nouveau(v: &str) -> Option<Self> {
        let ok = !v.is_empty()
            && v.len() <= 64
            && v.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
        ok.then(|| Self(v.to_owned()))
    }

    /// Valeur.
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

/// Rattachement d'un utilisateur, avec son rôle.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Habilitation {
    /// Responsable d'un cabinet.
    Responsable {
        /// Cabinet.
        cabinet: CabinetId,
    },
    /// Gestionnaire de paie d'un cabinet.
    Gestionnaire {
        /// Cabinet.
        cabinet: CabinetId,
    },
    /// Employeur : un dossier.
    Employeur {
        /// Cabinet mandaté sur le dossier.
        cabinet: CabinetId,
        /// Code du dossier.
        dossier: String,
    },
    /// Salarié : ses propres bulletins.
    Salarie {
        /// Cabinet mandaté sur le dossier.
        cabinet: CabinetId,
        /// Code du dossier.
        dossier: String,
        /// Code du salarié.
        salarie: String,
    },
    /// Manager : les congés de son équipe.
    Manager {
        /// Cabinet mandaté sur le dossier.
        cabinet: CabinetId,
        /// Code du dossier.
        dossier: String,
        /// Codes des salariés de l'équipe.
        equipe: Vec<String>,
    },
}

impl Habilitation {
    /// Cabinet de rattachement.
    pub(crate) fn cabinet(&self) -> CabinetId {
        match self {
            Self::Responsable { cabinet }
            | Self::Gestionnaire { cabinet }
            | Self::Employeur { cabinet, .. }
            | Self::Salarie { cabinet, .. }
            | Self::Manager { cabinet, .. } => *cabinet,
        }
    }

    /// Ce rôle exige-t-il une authentification multifacteur ?
    pub(crate) fn exige_mfa(&self) -> bool {
        matches!(
            self,
            Self::Responsable { .. } | Self::Gestionnaire { .. } | Self::Employeur { .. }
        )
    }

    /// Libellé du rôle.
    pub(crate) fn libelle(&self) -> &'static str {
        match self {
            Self::Responsable { .. } => "Responsable",
            Self::Gestionnaire { .. } => "Gestionnaire",
            Self::Employeur { .. } => "Employeur",
            Self::Salarie { .. } => "Salarié",
            Self::Manager { .. } => "Manager",
        }
    }
}

/// Action demandée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action<'a> {
    /// Écran 01 : liste des dossiers du cabinet.
    ListerDossiers,
    /// Écrans 02, 04 (lecture) et 05 : un dossier.
    LireDossier {
        /// Dossier.
        dossier: &'a str,
    },
    /// Écran 03 : la fiche d'un salarié.
    LireSalarie {
        /// Dossier.
        dossier: &'a str,
        /// Salarié.
        salarie: &'a str,
    },
    /// Écran 06 et PDF : le bulletin d'un salarié.
    LireBulletin {
        /// Dossier.
        dossier: &'a str,
        /// Salarié.
        salarie: &'a str,
    },
    /// Faire expliquer un bulletin par l'IA locale (ADR-0024) : rôles du cabinet seulement. Les
    /// autres lecteurs du bulletin reçoivent l'explication déterministe, sans IA.
    ExpliquerBulletinIa {
        /// Dossier.
        dossier: &'a str,
        /// Salarié.
        salarie: &'a str,
    },
    /// Confirmer la saisie du mois d'un salarié.
    ConfirmerVariables {
        /// Dossier.
        dossier: &'a str,
        /// Salarié.
        salarie: &'a str,
    },
    /// Lancer le calcul d'un dossier.
    LancerCalcul {
        /// Dossier.
        dossier: &'a str,
    },
    /// Créer un dossier employeur dans le cabinet.
    CreerDossier,
    /// Saisir (créer ou modifier) les données d'un dossier : dossier, établissements, salariés,
    /// contrats et variables du mois.
    SaisirDossier {
        /// Dossier.
        dossier: &'a str,
    },
    /// Décision de l'employeur (ou du manager de l'équipe) sur une demande de congé : premier
    /// niveau du workflow de `paie_conges::demande` (rôle `Manager`).
    GererCongesEquipe {
        /// Dossier.
        dossier: &'a str,
        /// Salarié.
        salarie: &'a str,
    },
    /// Écran de la DSN mensuelle d'essai d'un dossier et téléchargement du fichier (qui contient
    /// les NIR des salariés : action journalisée).
    PreparerDsn {
        /// Dossier.
        dossier: &'a str,
    },
    /// DPAE d'essai d'un salarié : écran et téléchargement du fichier (qui contient le NIR :
    /// action journalisée). Essai seulement, rien n'est transmis.
    PreparerDpae {
        /// Dossier.
        dossier: &'a str,
        /// Salarié.
        salarie: &'a str,
    },
    /// Compteurs et demandes de congés de tout le dossier.
    LireCongesDossier {
        /// Dossier.
        dossier: &'a str,
    },
    /// Compteurs et demandes de congés d'un salarié.
    LireConges {
        /// Dossier.
        dossier: &'a str,
        /// Salarié.
        salarie: &'a str,
    },
    /// Saisir une demande de congé (le salarié, ou le gestionnaire pour son compte).
    DemanderConge {
        /// Dossier.
        dossier: &'a str,
        /// Salarié.
        salarie: &'a str,
    },
    /// Décision du gestionnaire sur une demande de congé : second niveau du workflow.
    DeciderCongeGestionnaire {
        /// Dossier.
        dossier: &'a str,
        /// Salarié.
        salarie: &'a str,
    },
    /// Annuler une demande de congé (le salarié ou le gestionnaire).
    AnnulerConge {
        /// Dossier.
        dossier: &'a str,
        /// Salarié.
        salarie: &'a str,
    },
    /// Tenir le compte de congés d'un salarié : date d'ancienneté, reprise d'une période de
    /// référence d'un autre logiciel (gestionnaire ou responsable du cabinet).
    GererCompteConges {
        /// Dossier.
        dossier: &'a str,
        /// Salarié.
        salarie: &'a str,
    },
    /// Clôturer la période de paie en cours d'un dossier : fige le mois, acquiert les congés et
    /// cumule les rémunérations de référence (gestionnaire ou responsable du cabinet).
    CloturerPeriode {
        /// Dossier.
        dossier: &'a str,
    },
}

impl Action<'_> {
    /// Description publiable (journal d'audit) : codes seulement, aucun nom.
    pub(crate) fn decrire(&self) -> String {
        match self {
            Self::ListerDossiers => "lister_dossiers".to_owned(),
            Self::LireDossier { dossier } => format!("lire_dossier dossier={dossier}"),
            Self::LireSalarie { dossier, salarie } => {
                format!("lire_salarie dossier={dossier} salarie={salarie}")
            }
            Self::LireBulletin { dossier, salarie } => {
                format!("lire_bulletin dossier={dossier} salarie={salarie}")
            }
            Self::ExpliquerBulletinIa { dossier, salarie } => {
                format!("expliquer_bulletin_ia dossier={dossier} salarie={salarie}")
            }
            Self::ConfirmerVariables { dossier, salarie } => {
                format!("confirmer_variables dossier={dossier} salarie={salarie}")
            }
            Self::LancerCalcul { dossier } => format!("lancer_calcul dossier={dossier}"),
            Self::CreerDossier => "creer_dossier".to_owned(),
            Self::SaisirDossier { dossier } => format!("saisir_dossier dossier={dossier}"),
            Self::CloturerPeriode { dossier } => format!("cloturer_periode dossier={dossier}"),
            Self::GererCompteConges { dossier, salarie } => {
                format!("gerer_compte_conges dossier={dossier} salarie={salarie}")
            }
            Self::GererCongesEquipe { dossier, salarie } => {
                format!("gerer_conges dossier={dossier} salarie={salarie}")
            }
            Self::PreparerDsn { dossier } => format!("preparer_dsn dossier={dossier}"),
            Self::PreparerDpae { dossier, salarie } => {
                format!("preparer_dpae dossier={dossier} salarie={salarie}")
            }
            Self::LireCongesDossier { dossier } => format!("lire_conges dossier={dossier}"),
            Self::LireConges { dossier, salarie } => {
                format!("lire_conges dossier={dossier} salarie={salarie}")
            }
            Self::DemanderConge { dossier, salarie } => {
                format!("demander_conge dossier={dossier} salarie={salarie}")
            }
            Self::DeciderCongeGestionnaire { dossier, salarie } => {
                format!("decider_conge dossier={dossier} salarie={salarie}")
            }
            Self::AnnulerConge { dossier, salarie } => {
                format!("annuler_conge dossier={dossier} salarie={salarie}")
            }
        }
    }

    /// L'action modifie-t-elle des données (journal des actions sensibles) ?
    pub(crate) fn sensible(&self) -> bool {
        matches!(
            self,
            Self::ConfirmerVariables { .. }
                | Self::ExpliquerBulletinIa { .. }
                | Self::LancerCalcul { .. }
                | Self::CreerDossier
                | Self::SaisirDossier { .. }
                | Self::CloturerPeriode { .. }
                | Self::GererCompteConges { .. }
                | Self::GererCongesEquipe { .. }
                | Self::PreparerDsn { .. }
                | Self::PreparerDpae { .. }
                | Self::DemanderConge { .. }
                | Self::DeciderCongeGestionnaire { .. }
                | Self::AnnulerConge { .. }
        )
    }

    fn dossier(&self) -> Option<&str> {
        match self {
            Self::ListerDossiers | Self::CreerDossier => None,
            Self::LireDossier { dossier }
            | Self::LancerCalcul { dossier }
            | Self::SaisirDossier { dossier }
            | Self::CloturerPeriode { dossier }
            | Self::PreparerDsn { dossier }
            | Self::LireCongesDossier { dossier }
            | Self::LireSalarie { dossier, .. }
            | Self::PreparerDpae { dossier, .. }
            | Self::LireBulletin { dossier, .. }
            | Self::ExpliquerBulletinIa { dossier, .. }
            | Self::ConfirmerVariables { dossier, .. }
            | Self::GererCongesEquipe { dossier, .. }
            | Self::GererCompteConges { dossier, .. }
            | Self::LireConges { dossier, .. }
            | Self::DemanderConge { dossier, .. }
            | Self::DeciderCongeGestionnaire { dossier, .. }
            | Self::AnnulerConge { dossier, .. } => Some(dossier),
        }
    }

    fn salarie(&self) -> Option<&str> {
        match self {
            Self::LireSalarie { salarie, .. }
            | Self::PreparerDpae { salarie, .. }
            | Self::LireBulletin { salarie, .. }
            | Self::ExpliquerBulletinIa { salarie, .. }
            | Self::ConfirmerVariables { salarie, .. }
            | Self::GererCongesEquipe { salarie, .. }
            | Self::GererCompteConges { salarie, .. }
            | Self::LireConges { salarie, .. }
            | Self::DemanderConge { salarie, .. }
            | Self::DeciderCongeGestionnaire { salarie, .. }
            | Self::AnnulerConge { salarie, .. } => Some(salarie),
            _ => None,
        }
    }
}

/// Refus d'autorisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refus {
    /// L'objet est hors du périmètre de l'utilisateur : répondu comme une donnée inexistante
    /// (404), pour ne pas révéler son existence.
    HorsPerimetre,
    /// Le rôle n'accorde pas cette action sur un objet de son périmètre (403).
    ActionInterdite,
}

impl Refus {
    /// Code stable, pour le journal.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::HorsPerimetre => "hors_perimetre",
            Self::ActionInterdite => "action_interdite",
        }
    }
}

fn une(h: &Habilitation, a: &Action<'_>) -> Result<CabinetId, Refus> {
    let dans = |d: &str| a.dossier().is_some_and(|x| x == d);
    match h {
        Habilitation::Responsable { cabinet } | Habilitation::Gestionnaire { cabinet } => match a {
            Action::GererCongesEquipe { .. } => Err(Refus::ActionInterdite),
            _ => Ok(*cabinet),
        },
        Habilitation::Employeur { cabinet, dossier } => match a {
            Action::ListerDossiers | Action::CreerDossier => Err(Refus::ActionInterdite),
            _ if !dans(dossier) => Err(Refus::HorsPerimetre),
            Action::LireDossier { .. }
            | Action::LireSalarie { .. }
            | Action::LireBulletin { .. }
            | Action::LireCongesDossier { .. }
            | Action::LireConges { .. }
            | Action::GererCongesEquipe { .. } => Ok(*cabinet),
            _ => Err(Refus::ActionInterdite),
        },
        Habilitation::Salarie {
            cabinet,
            dossier,
            salarie,
        } => match a {
            Action::ListerDossiers | Action::CreerDossier => Err(Refus::ActionInterdite),
            _ if !dans(dossier) => Err(Refus::HorsPerimetre),
            _ if a.salarie().is_some_and(|s| s != salarie) => Err(Refus::HorsPerimetre),
            Action::LireBulletin { .. }
            | Action::LireConges { .. }
            | Action::DemanderConge { .. }
            | Action::AnnulerConge { .. } => Ok(*cabinet),
            _ => Err(Refus::ActionInterdite),
        },
        Habilitation::Manager {
            cabinet,
            dossier,
            equipe,
        } => match a {
            Action::ListerDossiers | Action::CreerDossier => Err(Refus::ActionInterdite),
            _ if !dans(dossier) => Err(Refus::HorsPerimetre),
            Action::GererCongesEquipe { salarie, .. } | Action::LireConges { salarie, .. }
                if equipe.iter().any(|s| s == salarie) =>
            {
                Ok(*cabinet)
            }
            Action::GererCongesEquipe { .. } | Action::LireConges { .. } => {
                Err(Refus::HorsPerimetre)
            }
            _ => Err(Refus::ActionInterdite),
        },
    }
}

/// Autorise `action` pour un utilisateur qui a `habilitations`. Renvoie le cabinet du contexte
/// tenant. Si aucune habilitation n'accorde l'action : `ActionInterdite` si l'une d'elles couvre
/// l'objet, `HorsPerimetre` sinon.
pub(crate) fn autoriser(
    habilitations: &[Habilitation],
    action: &Action<'_>,
) -> Result<CabinetId, Refus> {
    let mut refus = Refus::HorsPerimetre;
    for h in habilitations {
        match une(h, action) {
            Ok(c) => return Ok(c),
            Err(Refus::ActionInterdite) => refus = Refus::ActionInterdite,
            Err(Refus::HorsPerimetre) => {}
        }
    }
    Err(refus)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    const C: CabinetId = CabinetId::depuis_octets([1; 16]);

    fn employeur() -> Habilitation {
        Habilitation::Employeur {
            cabinet: C,
            dossier: "alpha".to_owned(),
        }
    }
    fn salarie() -> Habilitation {
        Habilitation::Salarie {
            cabinet: C,
            dossier: "alpha".to_owned(),
            salarie: "a-1".to_owned(),
        }
    }
    fn manager() -> Habilitation {
        Habilitation::Manager {
            cabinet: C,
            dossier: "alpha".to_owned(),
            equipe: vec!["a-1".to_owned()],
        }
    }

    /// L'explication par l'IA est réservée aux rôles du cabinet (ADR-0024) : l'employeur, le
    /// salarié et le manager lisent le bulletin et son explication déterministe, jamais un texte
    /// généré non validé.
    #[test]
    fn expliquer_bulletin_ia_reserve_au_cabinet() {
        let a = Action::ExpliquerBulletinIa {
            dossier: "alpha",
            salarie: "a-1",
        };
        assert_eq!(
            autoriser(&[Habilitation::Responsable { cabinet: C }], &a),
            Ok(C)
        );
        assert_eq!(
            autoriser(&[Habilitation::Gestionnaire { cabinet: C }], &a),
            Ok(C)
        );
        for h in [employeur(), salarie(), manager()] {
            assert_eq!(
                autoriser(std::slice::from_ref(&h), &a),
                Err(Refus::ActionInterdite),
                "{h:?}"
            );
            assert!(
                autoriser(
                    std::slice::from_ref(&h),
                    &Action::LireBulletin {
                        dossier: "alpha",
                        salarie: "a-1"
                    }
                )
                .is_ok()
                    || matches!(h, Habilitation::Manager { .. })
            );
        }
        let ailleurs = Action::ExpliquerBulletinIa {
            dossier: "beta",
            salarie: "a-1",
        };
        assert_eq!(
            autoriser(&[employeur()], &ailleurs),
            Err(Refus::HorsPerimetre)
        );
        assert!(a.sensible(), "journalisée avant l'appel au modèle");
    }

    /// Matrice complète : chaque rôle contre chaque action, dans et hors de son périmètre.
    #[test]
    fn matrice_des_roles() {
        use Action::*;
        let ok = Ok(C);
        let interdit = Err(Refus::ActionInterdite);
        let hors = Err(Refus::HorsPerimetre);
        let actions = [
            ListerDossiers,
            LireDossier { dossier: "alpha" },
            LireSalarie {
                dossier: "alpha",
                salarie: "a-1",
            },
            LireBulletin {
                dossier: "alpha",
                salarie: "a-1",
            },
            LireBulletin {
                dossier: "alpha",
                salarie: "a-2",
            },
            LireBulletin {
                dossier: "beta",
                salarie: "a-1",
            },
            ConfirmerVariables {
                dossier: "alpha",
                salarie: "a-1",
            },
            LancerCalcul { dossier: "alpha" },
            GererCongesEquipe {
                dossier: "alpha",
                salarie: "a-1",
            },
            GererCongesEquipe {
                dossier: "alpha",
                salarie: "a-2",
            },
            PreparerDsn { dossier: "alpha" },
            LireCongesDossier { dossier: "alpha" },
            LireConges {
                dossier: "alpha",
                salarie: "a-1",
            },
            LireConges {
                dossier: "alpha",
                salarie: "a-2",
            },
            DemanderConge {
                dossier: "alpha",
                salarie: "a-1",
            },
            DeciderCongeGestionnaire {
                dossier: "alpha",
                salarie: "a-1",
            },
            AnnulerConge {
                dossier: "alpha",
                salarie: "a-1",
            },
            CreerDossier,
            SaisirDossier { dossier: "alpha" },
            SaisirDossier { dossier: "beta" },
            PreparerDpae {
                dossier: "alpha",
                salarie: "a-1",
            },
            PreparerDpae {
                dossier: "beta",
                salarie: "a-1",
            },
        ];
        let attendus: [(Habilitation, [Result<CabinetId, Refus>; 22]); 5] = [
            (
                Habilitation::Responsable { cabinet: C },
                [
                    ok, ok, ok, ok, ok, ok, ok, ok, interdit, interdit, ok, ok, ok, ok, ok, ok, ok,
                    ok, ok, ok, ok, ok,
                ],
            ),
            (
                Habilitation::Gestionnaire { cabinet: C },
                [
                    ok, ok, ok, ok, ok, ok, ok, ok, interdit, interdit, ok, ok, ok, ok, ok, ok, ok,
                    ok, ok, ok, ok, ok,
                ],
            ),
            (
                employeur(),
                [
                    interdit, ok, ok, ok, ok, hors, interdit, interdit, ok, ok, interdit, ok, ok,
                    ok, interdit, interdit, interdit, interdit, interdit, hors, interdit, hors,
                ],
            ),
            (
                salarie(),
                [
                    interdit, interdit, interdit, ok, hors, hors, interdit, interdit, interdit,
                    hors, interdit, interdit, ok, hors, ok, interdit, ok, interdit, interdit, hors,
                    interdit, hors,
                ],
            ),
            (
                manager(),
                [
                    interdit, interdit, interdit, interdit, interdit, hors, interdit, interdit, ok,
                    hors, interdit, interdit, ok, hors, interdit, interdit, interdit, interdit,
                    interdit, hors, interdit, hors,
                ],
            ),
        ];
        for (h, ligne) in attendus {
            for (a, attendu) in actions.iter().zip(ligne) {
                assert_eq!(
                    autoriser(std::slice::from_ref(&h), a),
                    attendu,
                    "{h:?} {a:?}"
                );
            }
        }
        assert_eq!(autoriser(&[], &ListerDossiers), hors, "aucune habilitation");
    }

    #[test]
    fn salarie_ne_lit_que_ses_bulletins() {
        let h = [salarie()];
        assert!(
            autoriser(
                &h,
                &Action::LireBulletin {
                    dossier: "alpha",
                    salarie: "a-1"
                }
            )
            .is_ok(),
            "contrôle positif"
        );
        assert_eq!(
            autoriser(
                &h,
                &Action::LireBulletin {
                    dossier: "alpha",
                    salarie: "a-2"
                }
            ),
            Err(Refus::HorsPerimetre)
        );
    }

    #[test]
    fn identifiant_utilisateur() {
        assert!(UtilisateurId::nouveau("u-gest_1").is_some());
        for mauvais in ["", "U", "a b", "é", &"x".repeat(65)] {
            assert!(UtilisateurId::nouveau(mauvais).is_none(), "{mauvais}");
        }
    }

    /// La DPAE d'essai porte le NIR : action sensible, journalisée, réservée au cabinet.
    #[test]
    fn dpae_sensible_et_reservee_au_cabinet() {
        let a = Action::PreparerDpae {
            dossier: "alpha",
            salarie: "a-1",
        };
        assert!(a.sensible());
        assert_eq!(a.decrire(), "preparer_dpae dossier=alpha salarie=a-1");
        assert_eq!(
            autoriser(&[Habilitation::Gestionnaire { cabinet: C }], &a),
            Ok(C)
        );
        assert_eq!(autoriser(&[salarie()], &a), Err(Refus::ActionInterdite));
    }

    /// La clôture d'une période modifie la paie : action sensible, journalisée avant exécution,
    /// réservée au cabinet (gestionnaire, responsable).
    #[test]
    fn cloture_sensible_et_reservee_au_cabinet() {
        let g = Action::GererCompteConges {
            dossier: "alpha",
            salarie: "a-0012",
        };
        assert!(g.sensible());
        assert_eq!(
            g.decrire(),
            "gerer_compte_conges dossier=alpha salarie=a-0012"
        );
        assert_eq!(autoriser(&[employeur()], &g), Err(Refus::ActionInterdite));
        let a = Action::CloturerPeriode { dossier: "alpha" };
        assert!(a.sensible());
        assert_eq!(a.decrire(), "cloturer_periode dossier=alpha");
        assert_eq!(
            autoriser(&[Habilitation::Gestionnaire { cabinet: C }], &a),
            Ok(C)
        );
        assert_eq!(autoriser(&[employeur()], &a), Err(Refus::ActionInterdite));
        assert_eq!(autoriser(&[salarie()], &a), Err(Refus::ActionInterdite));
    }
}
