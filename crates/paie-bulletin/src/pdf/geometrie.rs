//! Géométrie du rendu PDF : dimensions de page, corps de texte, espacements, couleurs (points
//! typographiques, composantes de gris). Aucun montant ni paramètre réglementaire.
//!
//! Toutes les valeurs numériques du rendu sont nommées ici : `mod.rs` n'a aucun littéral.

pub(super) const LARGEUR: f32 = 595.0;
pub(super) const HAUTEUR: f32 = 842.0;
pub(super) const MARGE: f32 = 36.0;
pub(super) const CORPS: f32 = 8.0;
pub(super) const CORPS_GRAND: f32 = 9.0;
pub(super) const INTERLIGNE: f32 = 10.0;
pub(super) const RELIEF: f32 = 2.5;
pub(super) const ZERO: f32 = 0.0;
pub(super) const UN: f32 = 1.0;
pub(super) const DEUX: f32 = 2.0;
pub(super) const MILLE: f32 = 1000.0;
pub(super) const COS_FILIGRANE: f32 = 0.866;
pub(super) const SIN_FILIGRANE: f32 = 0.5;
pub(super) const TAILLE_FILIGRANE: f32 = 30.0;
pub(super) const TEINTE_FILIGRANE: f32 = 0.82;
pub(super) const GRIS_CLAIR: f32 = 0.92;
pub(super) const EPAISSEUR_TRAIT: f32 = 0.5;
pub(super) const ESPACE_LIGNE: f32 = 1.5;
pub(super) const ESPACE_TABLEAU: f32 = 4.0;
pub(super) const ESPACE_BLOC: f32 = 6.0;
pub(super) const TITRE_ENCART: f32 = 10.0;
pub(super) const TITRE_SECTION: f32 = 11.0;
pub(super) const TITRE_DOCUMENT: f32 = 14.0;
pub(super) const TAILLE_TRACE: f32 = 6.5;
pub(super) const RESERVE_ENTETE: f32 = 30.0;
pub(super) const RESERVE_NET: f32 = 26.0;
pub(super) const HAUTEUR_NET: f32 = 22.0;
pub(super) const BASE_NET: f32 = 15.0;
pub(super) const RETRAIT_NET: f32 = 6.0;
pub(super) const SAUT_NET: f32 = 28.0;
/// Largeur (en millièmes d'em) d'un glyphe hors table : celle du chiffre.
pub(super) const LARGEUR_PAR_DEFAUT: u16 = 556;
