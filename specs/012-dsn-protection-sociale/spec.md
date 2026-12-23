# Spec : déclarer en DSN la protection sociale complémentaire et le forfait social

Issue : « DSN : déclarer la protection sociale complémentaire et le forfait social ». ADR : [ADR-0024](../../docs/adr/ADR-0024-dsn-protection-sociale-complementaire.md).

## Problème
Le moteur calcule la prévoyance (tranches 1 et 2), les frais de santé et le forfait social
(`specs/006-protection-sociale-complementaire/`), mais la DSN ne les déclarait pas : lignes
`non_declaree`, essai seulement, réel refusé. Une DSN réelle est impossible tant que ces
cotisations manquent.

## Ce que l'utilisateur obtient
1. À l'écran d'un établissement, il saisit pour chaque contrat collectif (prévoyance, frais de
   santé) sa **référence**, le **code de l'organisme** et, sur instruction de l'organisme, le
   **délégataire de gestion**. À l'écran d'un salarié, il saisit les codes d'**option** et de
   **population** que l'organisme lui a fournis (facultatifs : la norme ne les demande que sur
   demande de l'organisme).
2. La DSN d'essai déclare, pour chaque contrat de l'établissement, une **adhésion**
   (`S21.G00.15`) et, pour chaque salarié qui y cotise, une **affiliation** (`S21.G00.70`), une base
   `31` de montant nul, ses composants (`S21.G00.79`) et une cotisation `059` (`S21.G00.81`) au
   montant total du salarié.
3. Le forfait social est déclaré à l'Urssaf : base `05`, cotisation individuelle `071` (assiette,
   montant, taux) et cotisation agrégée CTP `479` (assiette, qualifiant `920`).
4. **Échec fermé** : contrat absent pour l'établissement, affiliation absente, en double ou sans
   cotisation, taux du forfait social différent de celui du CTP : aucune DSN, motif affiché.

## Exigences
- E1. Générateur pur ; aucun code de la norme dans le code, sauf la règle de la norme « base 31 à
  zéro » ; codes et grandeurs dans `crates/paie-dsn/donnees/correspondance-P27V01.toml`.
- E2. Réconciliation : par salarié, Σ cotisations `059` = Σ (salarial + patronal) des lignes
  `complementaire` du bulletin ; Σ81 Urssaf (071 comprise) = Σ23 (479 comprise).
- E3. Chaque montant déclaré nouveau a un test à attendu recalculé depuis la définition de sa
  rubrique, sur un cas qui le distingue du montant voisin (`regle_dsn_protection_sociale_*`).
- E4. Fixtures `fixtures/dsn/generees/` régénérées, 0 anomalie avec DSN-Val 2027.1.0.6 (local).
- E5. Mutations ciblées tuées ; `just ci` vert.

## Hors périmètre
- Versement à l'organisme complémentaire (`S21.G00.20` et `55`) : facultatif selon le cahier
  (§ 2.2.4.4, à l'échéance de paiement du contrat). Non écrit.
- Un contrat commun à la prévoyance et à la santé (une seule adhésion) ; plusieurs contrats d'une
  même nature ; ayants droit (`S21.G00.70.007` à `.011`), dates d'affiliation (`.014`, `.015`) ;
  cotisations d'établissement (`S21.G00.82`) ; régularisations (CTP 478).
