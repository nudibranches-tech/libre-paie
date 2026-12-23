# Plan : DSN de la protection sociale complémentaire et du forfait social

**Spec** : `specs/012-dsn-protection-sociale/spec.md`

## Architecture
- **Table** (`correspondance-P27V01.toml`) : nature de ligne `complementaire` ; section `[adhesion]`
  (codes du personnel couvert) ; une section `[[complementaire]]` par nature de contrat (base,
  code, lignes, montant, `[[complementaire.composant]]`) ; forfait social : `[[base]]` 05,
  `[[individuelle]]` 071 avec `taux_exige = "8.00"`, `[[agregee]]` 479. Le chargement refuse une
  nature en double, une ligne `complementaire` sans contrat ou partagée, un montant ou un composant
  qui lit une ligne hors du contrat, un code hors de l'énumération du catalogue.
- **Entrée** (`paie_dsn::generateur`) : `DsnMensuelleEntree.adhesions: Vec<AdhesionEntree>` (au
  plus une par nature) et `SalarieEntree.affiliations: Vec<AffiliationEntree>`.
- **Modèle** : blocs `S21.G00.15` (enfant de l'établissement, avant les versements) et
  `S21.G00.70` (enfant du contrat, avant la retraite complémentaire) ; `S21.G00.78.005`.
- **Générateur** : identifiants techniques par rang (adhésion : rang dans l'établissement,
  affiliation : rang dans le salarié) ; personnel couvert « 01 » si un salarié de la déclaration
  est affilié, sinon « 02 » ; aucun versement à l'organisme complémentaire.
- **Serveur** : `EtablissementDeclare.prevoyance` et `.sante` (facultatifs en bloc),
  `SalarieDeclare.affiliations` (codes facultatifs) ; `salarie_entree` affilie tout salarié aux
  deux contrats (le moteur refuse un bulletin sans eux) ; écrans 05 et 06 (formulaires
  déclaratifs) complétés dans le style existant.

## Vérification de la constitution (`CLAUDE.md`)
| Principe | Résultat |
|---|---|
| 1. Règle prouvée | Montants déclarés recalculés hors du générateur et du moteur par un relecteur indépendant ; correspondance `non_validee` : rien n'entre dans « Règles prouvées » |
| 2. Aucun taux en dur | Le taux du CTP 479 est une donnée de la table, sourcée ; le taux de calcul reste dans `referentiel/` |
| 3, 4. IA | Non concernée |
| 5. Multi-tenant | Données saisies dans le document déclaratif chiffré du dossier (ADR-0022), mêmes contrôles d'accès ; aucun nouveau stockage |
| 6. Données réelles | Références de contrats inventées ; organismes de test de la table publique de la norme (« assureur test pour les éditeurs ») |
| 7. Honnêteté | `CONFORMITE.md` et `STATUS.md` : choix déduits (`infere`) et question juridique ouverte |
| 8. Échec fermé | Adhésion ou affiliation manquante, en double, sans cotisation, taux du CTP différent : refus |

## Sources (consultées le 2026-12-23)
- Cahier technique DSN CT2027.1.3 (P27V01) : § 2.2.4.1 à 2.2.4.4 ; blocs S21.G00.15, 70, 78, 79, 81
  (définitions et contrôles). Consultation seulement : seules des données factuelles (codes,
  identifiants) sont reprises.
- Urssaf, table des CTP (CTP 479 « forfait social 8 % », en vigueur depuis le 01/01/2016) et
  tableau d'équivalence DI/DA (données ouvertes, export du 2026-12-23, sha256
  `42304241032a837b67452fd144014cf89fb3982d29a69c5bd68c363ba60fdf62`, non versionné) : CTP 479,
  version 1.9 du 01/01/2023 : base 05, code 071, qualifiant 920.
- Organismes de test : table des sociétés d'assurance de la norme, relue dans DSN-Val 2027.1.0.6
  (rien n'en est versionné).
- ADR : 0005, 0007, 0010, 0022.
