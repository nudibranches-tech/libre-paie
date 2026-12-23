# Plan : mois incomplets des congés

**Spec** : `specs/011-conges-mois-incomplet/spec.md`. **ADR** : ADR-0003 (règles en Catala), ADR-0007 (référentiel bitemporel), ADR-0020 (clôture), ADR-0023 (cette fonctionnalité).

**Sources** (base LEGI de la DILA, `fixtures/sources/regles/legi-articles.txt`, mises à jour jusqu'au 18/12/2026, lue le 23/12/2026, pas encore relue sur Légifrance) : C. trav. L. 3141-3 (LEGIARTI000033020826), L. 3141-4 (LEGIARTI000033020822), L. 3141-5 (LEGIARTI000053153300), L. 3141-5-1 (LEGIARTI000049459068), L. 3141-7 (LEGIARTI000033020801) ; CCN Syntec 5.1, 2. et 5.5 (base KALI).

## Contrôle de la constitution
- Règle prouvée : `EquivalenceMois` est NV, ses attendus sont de l'auteur ; aucune ligne « conforme ». Question juridique ouverte pour les lectures.
- Aucun paramètre en dur : 4 semaines et 24 jours au référentiel (`non_validee`) ; le 7 (jours d'une semaine) et le 1 (un mois au plus) sont des constantes du calendrier et de la règle.
- L'IA n'intervient pas ; le gestionnaire déclare des parts, le moteur calcule les jours.
- Multi-tenant : route sous `autoriser`, compte écrit à version attendue ; tests `tenant_*` et `tenant_pg_*`.
- Échec fermé : mois avec absence refusé, paramètres inconnus à l'instant de la clôture refusés, ancienne forme stockée illisible, reprise avant l'entrée refusée.

## Architecture

```mermaid
flowchart LR
  CL[cloture::preparer] -->|mois sans absence| PP[conges::parts_presence]
  PP --> EQ[paie-conges : part_mois_contrat → Catala EquivalenceMois]
  CL -->|absence, arrêt| RF[refus du mois : AcquisitionRefusee]
  PP --> AC[conges::acquerir_mois_clos → Journal::acquerir_mois]
  AC -->|refus de paie-conges| RF
  RG[POST conges/regularisation] --> RM[conges::regulariser_mois → Journal::acquerir_mois_declare]
  AN[POST conges/anciennete] --> RM
  RM --> RF
  RF -->|période incomplète| BL[refus : saisie, validation, bulletin d'un congé imputé dessus]
```

- `paie-conges` : `part_mois_contrat`, `ParametresEquivalence`, `besoins_equivalence`, `Journal::acquerir_mois_declare`, `Source::Acquisition::declaration`.
- Serveur : `CompteConges::acquisitions_refusees` (forme stockée `RefusStocke`), `parts_presence`, `acquerir_mois_clos`, `regulariser_mois`, `declarer_anciennete` avec relance, `reprendre_exercice` bornée par l'entrée, contrôle d'imputation dans `soumettre` et `decider`, refus par période dans `reprise_conges`.
- Écran 09 : alerte par période incomplète, formulaires « Régulariser » et « Relancer », historique des mois régularisés ; écran 08 : pastille « Incomplet » si une période l'est.
