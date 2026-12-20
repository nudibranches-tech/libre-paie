# Plan : congés dans le bulletin, clôture mensuelle et congés d'ancienneté Syntec

**Spec** : `specs/008-conges-bulletin-cloture/spec.md`. **ADR** : ADR-0003 (règles en Catala), ADR-0007 (non émissible), ADR-0008 (montants, arrondis nommés), ADR-0017 (congés dans le serveur), ADR-0020 (cette fonctionnalité).

**Sources** (extraits des données ouvertes de la DILA versionnés au dépôt, consultés le 20/12/2026, pas encore relus sur Légifrance) : C. trav. L. 3141-3, L. 3141-4, L. 3141-5, L. 3141-7, L. 3141-13, L. 3141-24 (base LEGI, `fixtures/sources/regles/legi-articles.txt`) ; CCN Syntec art. 5.1 (KALIARTI000047513845) et 5.5 (base KALI, `fixtures/sources/regles/kali-syntec-articles.txt`).

## Architecture

```mermaid
flowchart LR
  subgraph Serveur["libre-paie (bordure)"]
    B[bilan du dossier] --> R[reprise_conges::preparer]
    R -->|variables de congés| C[Calculateur : bulletin scellé]
    R -->|motif| X[refus à l'étape « congés »]
    H[POST /dossiers/d/cloture] --> CL[cloture::preparer]
    CL --> A[conges::acquerir_mois_entier]
    CL --> RR[rémunération de référence : brut du bulletin scellé]
    CL --> D[(Depot::cloturer : atomique)]
  end
  R --> PC[paie-conges : jours_pris_du_mois, variables_du_mois_indemnite, maintien_au_prorata]
  A --> PC2[paie-conges : acquerir_mois → AcquisitionConges + CongesAnciennete en mai]
  PC --> CA[Catala : IndemniteConges, Arrondis]
  PC2 --> CA2[Catala : AcquisitionConges, CongesAnciennete]
```

- `paie-conges` : `MoisAcquisition::date_anciennete` remplace `annees_anciennete` ; `acquerir_mois` attribue l'ancienneté le mois d'ouverture (`Source::AncienneteSyntec`), atomiquement ; `Journal::reprendre_exercice` (`Source::Reprise`, trois parts) ; `jours_supplementaires_conventionnels` retirés des jours de droit du dixième ; `maintien_au_prorata` (Catala `Arrondis.arrondi_centime_plus_proche`) ; `jours_decomptes_du_mois` ; `ParametresIndemnite` (seuls les deux paramètres de l'indemnité, résolus au même instant que le bulletin).
- `serveur/reprise_conges.rs` : cas couvert vérifié, puis assemblage ; fonction pure.
- `serveur/cloture.rs` : préparation pure de la clôture ; `Depot::clotures` et `Depot::cloturer` (atomique) ; route et `Action::CloturerPeriode`.
- Vues : section « Clôture » de l'écran 05 ; rémunérations de référence et date d'ancienneté à l'écran 09.

## Vérification des principes

| Principe | Résultat |
|---|---|
| 1. Règle prouvée | Tests `regle_*` à attendus calculés à la main depuis les sources ; aucune règle n'est dite conforme (règles NV, questions juridiques ouvertes). |
| 2. Aucun paramètre en dur | Paliers d'ancienneté, mois d'ouverture, fraction, jours par mois : référentiel. La liste fermée des gains cumulés est une liste de rubriques, pas un paramètre réglementaire. |
| 3. IA | Non concernée. |
| 5. Multi-tenant | `Depot::clotures` et `Depot::cloturer` reçoivent le `Tenant` ; tests `tenant_cloture_*` (routes) et `tenant_depot_clotures` (dépôt), avec contrôles positifs. |
| 6. Données fictives | Démonstration fictive ; aucune donnée réelle. |
| 7. Honnêteté | `STATUS.md`, `CONFORMITE.md` : écarts écrits, dépôt PostgreSQL absent. |
| 8. Échec fermé | Tout cas non couvert refuse le calcul ou l'acquisition avec son motif ; date d'ancienneté sans défaut. |

## Questions juridiques ouvertes
- « Congés d'ancienneté Syntec (CCN 5.1, 2.) : ancienneté dans l'entreprise, rattachement et unité ».
- « Congés payés : assiette de la rémunération de référence, maintien pendant le congé et mois incomplets (L. 3141-24) ».
