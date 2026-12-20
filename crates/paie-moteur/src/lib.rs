//! Pipeline de calcul du bulletin de paie, pur et déterministe (ADR-0005).
//!
//! Le noyau ([`calculer`]) n'a ni entrées-sorties ni horloge : il reçoit les entrées du mois et un
//! [`Instantane`](paie_referentiel::Instantane) du référentiel, résolu à la date du fait
//! générateur et à un instant exact de connaissance (ADR-0009). Il enchaîne les champs
//! d'application Catala de `regles/`, compilés en Rust dans `paie-regles`.
//!
//! - Chaque ligne porte sa [`Justification`] : règle Catala (fichier, ligne, article),
//!   paramètres (avec l'`id` de leur valeur) et arrondi nommé.
//! - Échec fermé : un paramètre absent ou mal typé, une règle en échec, une situation non prise en
//!   charge donnent une [`ErreurCalcul`], jamais une valeur par défaut.
//! - Une valeur `non_validee` permet de calculer, mais le bulletin est marqué non émissible
//!   (ADR-0007).
//! - Le bulletin contient la version du moteur, l'empreinte des entrées et celle de l'instantané.

mod bulletin;
mod calcul;
mod entrees;
mod erreur;
mod justification;
pub mod nombre;
mod parametres;
mod protection_sociale;
mod scelle;
mod statut_regles;
mod validation;

pub use bulletin::{Bulletin, Ligne, Nature, Pas, Rejeu, Rgdu};
pub use calcul::{calculer, empreinte_entrees, version_moteur};
pub use entrees::{
    Absence, ArretMaladie, CategorieEffectif, CategorieEffectifHs, CongesPris, Contrat, Cumuls,
    Dossier, EntreesBulletin, Etablissement, IndemniteCompensatrice, LotHeuresSupplementaires,
    NatureAbsence, NatureContrat, OrigineArret, Prime, Regularisation, Salarie, Statut,
    TempsTravail, Variables,
};
pub use erreur::{ErreurCalcul, Resultat};
pub use justification::{EtapeMoteur, Justification, Origine, RegleCatala, regle};
pub use nombre::Nombre;
pub use parametres::{Besoin, ParametreUtilise, besoins, ids, resoudre_instantane};
pub use protection_sociale::{CategoriePrevoyance, ContratsPsc, GarantiesCategorie};
pub use scelle::{BulletinScelle, calculer_scelle};
pub use statut_regles::{
    EtatRegle, PERIMETRE_INCOMPLET, etats_des_regles, fermeture, motifs_regles_non_validees,
    regles_engendrees,
};
pub use validation::{CHAMPS_SIGNES, valider};
