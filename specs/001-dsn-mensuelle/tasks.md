# Tâches : DSN mensuelle P27V01

Légende : `[x]` fait et prouvé dans la PR de phase 1 ; `[ ]` à faire. Les tâches `[P]` peuvent se faire en parallèle. Chaque tâche de code précise son test.

## Phase 1 : spécification, catalogue, fixtures

- [x] T001 `specs/001-dsn-mensuelle/{spec,plan,tasks}.md` (méthode Spec Kit adaptée)
- [x] T002 Récupérer le cahier CT2027.1.3, le tableur `datatypes`, le tableau des usages et la note différentielle ; consigner références, dates et sha256 (`fixtures/dsn/P27V01/README.md`)
- [x] T003 Extraire le catalogue : `blocs.toml`, `rubriques.toml`, `types.toml` (outil `outils/extraire_catalogue.py`, sortie déterministe)
- [x] T004 Extraire et classer les contrôles : `controles.toml` (outil `outils/extraire_controles.py`)
- [x] T005 Fixture synthétique valide (2 salariés Syntec) + explication ligne à ligne ; **0 anomalie avec DSN-Val 2027.1.0.6** (relevé local du 2026-12-18)
- [x] T006 Cinq fixtures invalides et `attendus.toml` (codes relevés sur DSN-Val)
- [x] T007 `docs/dsn/depot.md` : trois canaux de dépôt, prérequis humains, DSN-Val comme oracle
- [x] T007b Ouvrir les questions : démarches de dépôt (action humaine), licence (`non_validee`), forfait jours (`non_validee`)

## Phase 2 : code Rust (après la création du workspace)

### Relecture et préparation

- [ ] T008 Relecture indépendante du classement de `controles.toml` (agent distinct, Opus) : passer `classement_relu` à `true` contrôle par contrôle, consigner les changements
- [x] T009 [P] Décision d'architecture « catalogue chargé à l'exécution » : ADR-0010 (proposée)
- [ ] T012 Recoupement exhaustif du cahier PDF et du tableur (rubriques, longueurs, énumérations) ; lire le journal de maintenance 2027.1.3 ; consigner tout écart

### Catalogue (Histoire 4)

- [x] T010 `paie-dsn/norme/` : structures typées et chargeur de `blocs.toml`, `rubriques.toml`, `types.toml`, `controles.toml`. Test `dsn_catalogue_charge_p27v01`
- [x] T011 Vérifications croisées : bloc parent connu, type connu, rubrique du contrôle connue, identifiants uniques. Test `dsn_catalogue_incoherent_refuse` (catalogues volontairement cassés)
- [x] T013 Compiler toutes les expressions du catalogue avec `regex` ; test des valeurs limites (NIR, dates, montants). Test `dsn_catalogue_regex_compilent`

### Parseur (Histoire 3)

- [x] T014 `physique/` : lecture Latin-1, `RUBRIQUE,'valeur'`, limites (256 caractères, taille du fichier), erreurs typées. Tests `dsn_parse_*`
- [x] T015 Cible `fuzz_parse_dsn` (dossier `fuzz/`) + propriétés `proptest` : jamais de panique
- [x] T016 Écriture du format physique (aller-retour parse puis écriture, octet pour octet sur les fixtures)

### Validateur (Histoire 2)

- [x] T017 Structure : ordre des blocs et cardinalités tirés de `blocs.toml`. Test `dsn_validation_structure_*`, y compris `CST-03`
- [x] T018 Formats, longueurs, énumérations, usage `O`/`I` du tableau des usages pour la DSN mensuelle (`CSL`, `CRE` sur énumération)
- [x] T019 Contrôles de syntaxe SIREN/SIRET (clé de Luhn) : `regle_s10_g00_01_001_csl11`, `regle_s10_g00_01_002_cch11` (test sur `invalide_siren_cle.dsn`)
- [x] T020 Contrôles du NIR : `regle_s21_g00_30_001_cch11/13/16`, `..._30_006_cch11` (test sur `invalide_nir_neuf.dsn`)
- [x] T021 `S90.G00.90.001/CST-11` (total de rubriques) et `S90.G00.90.002` ; puis les contrôles `deterministe` p1 par bloc, du plus bloquant au moins, jusqu'à la couverture visée (SC-003). Rapport : anomalies **et** contrôles non évalués (FR-005)

### Générateur (Histoire 1)

- [x] T022 `DsnMensuelleEntree` : type d'entrée ; demande de révision numérotée si `paie-types` doit changer
- [x] T023 Génération des blocs S10, S20, S21, S90 depuis le catalogue ; total de rubriques calculé ; échec fermé (scénarios 3 et 4)
- [~] T024 Golden : **modifié en phase 2** : la fixture de phase 1 a des montants arbitraires qu'aucun bulletin ne produit ; le générateur part des bulletins du moteur (`tests/golden/cas/`) et ses sorties sont figées dans `fixtures/dsn/generees/` (test `generation.rs`, déterminisme compris). La fixture de phase 1 reste la référence du validateur

### Preuves et conformité

- [x] T025 Test `tenant_dsn_*` : isolation (deux dossiers en parallèle) avec contrôle positif
- [x] T026 Recoupement avec DSN-Val sur les 6 fixtures ; consigner les écarts dans `CONFORMITE.md`
- [ ] T027 `STATUS.md` et `CONFORMITE.md` : ce que les tests prouvent, périmètre, écarts connus (dont la licence du catalogue et le forfait jours) ; revue juridique (CLAUDE.md, processus 5)

### Bilan de la phase 2

- Validateur : 307 contrôles `deterministe` implémentés sur 345 (223 sur 253 en p1, soit 88 % : SC-003 atteint), chacun avec cas positif et négatif ; 108 contrôles listés non évalués.
- Générateur : 8 DSN générées depuis les bulletins de référence, 0 anomalie avec DSN-Val 2027.1.0.6 (relevé local).
- Restent ouverts : T008 (relecture du classement : des p2 s'appliquent à la DSN mensuelle et des `deterministe` exigent une table ou un bloc absent du catalogue), T012, T027 (revue juridique de la table de correspondance), arrêts, heures supplémentaires, primes, fin de contrat (bloc S21.G00.62 à ajouter au catalogue).

## Dépendances

T002 → T003, T004 → T005, T006 → T010 → T011, T013 → T014 → T015, T016 → T017 → T018 → T019, T020, T021 → T022 → T023 → T024 → T026 → T027.
T008, T009, T012 en parallèle de T010. T025 après T024.

## Hors périmètre (autres issues à ouvrir quand la DSN mensuelle est mûre)

DSN événementielles, DPAE, ingestion AEE/ARE/CCO/BAN/CRM, client API de dépôt, échéances 5 et 15, FPOC, capture des tables de référence.
