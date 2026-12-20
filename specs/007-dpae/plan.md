# Plan d'implémentation : DPAE (signalement DSN de nature 10, essai)

**Spec** : `specs/007-dpae/spec.md`

## Résumé

Une crate `paie-dpae` : catalogue embarqué du signalement DPAE, données d'embauche typées, générateur
pur d'un fichier d'essai, validateur natif (entrée non fiable, fuzzée), règle de délai du Code du
travail avec un paramètre daté du référentiel. DSN-Val sert d'oracle local, hors dépôt et hors CI.

## Contexte technique

- Rust, `forbid(unsafe_code)`, `snafu`, aucune indexation ni `unwrap` hors tests.
- Dépendances : `paie-dsn` (lecture du format physique, compilation des expressions du cahier),
  `paie-referentiel` (paramètre daté, dates `time`), `serde`/`toml`, `regex`, `sha2`. Aucune
  dépendance tierce nouvelle.
- Aucun stockage, aucune horloge : la date et l'heure de constitution sont des entrées.

## Vérification de la constitution

| Principe | Application |
|---|---|
| 1. Règle prouvée | Tests `regle_dpae_*` sourcés (L. 1221-10, R. 1221-… : textes DILA capturés), attendus calculés au calendrier, indépendamment du code |
| 2. Pas de seuil en dur | Délai d'anticipation dans `referentiel/divers/` ; bornes de la **norme** (fraction, âge, six mois) dans `donnees/constantes-P27V01.toml`, citées par leur contrôle |
| 3 et 4. IA | Aucune IA dans la crate |
| 5. Multi-tenant | Crate pure, sans données stockées ; `tenant_dpae_deux_dossiers_en_parallele` et son contrôle positif |
| 6. Pas de donnée réelle | Identifiants fictifs prouvés absents de l'annuaire public (requêtes datées), NIR de commune inexistante |
| 7. Honnêteté | Rapport des contrôles non évalués ; `STATUS.md` et `CONFORMITE.md` |
| 8. Échec fermé | Refus à la moindre anomalie bloquante, paramètre absent = refus |

## ADR et sources

| Référence | Usage |
|---|---|
| ADR-0019 | Choix du format, essai seulement, crate séparée |
| ADR-0010 | Catalogue de la norme en données embarquées, DSN-Val oracle local |
| ADR-0007, ADR-0009 | Paramètre de délai bitemporel |
| Cahier CT2027.1.3 (06/11/2026), tableurs `dsn-datatypes-CT2027.xlsx` (révision 20261203) et `dsn-tableau-des-usages-CT2027.1.xlsx` | Données factuelles seulement (codes, types, longueurs, usages, identifiants de contrôles) |
| Fiche n° 3300 de la base de connaissances net-entreprises « Déclaration préalable à l'embauche (DPAE) en DSN » (modifiée le 15/10/2026, consultée le 2026-12-20) | Calendrier et caractère facultatif ; source secondaire pour la date d'ouverture |
| C. trav. L. 1221-10 s., R. 1221-1 s. (DILA, base LEGI) | Obligation, délai, contenu |

## Structure

```
crates/paie-dpae/
  src/{catalogue,entree,generateur,outils,rapport}.rs
  src/validation/{mod,message,controles,droit}.rs
  donnees/{constantes,traitement-controles}-P27V01.toml
  tests/{generation,controles,vie_privee,robustesse,regles}.rs, cas-controles.toml
  fuzz/ (hors workspace)
fixtures/dpae/P27V01/   catalogue + outils d'extraction
fixtures/dpae/generees/ cas de référence figés
fixtures/dpae/synthetique/ fixtures invalides + relevé DSN-Val
fixtures/sources/dpae/  articles du Code du travail (DILA)
referentiel/divers/       délai d'anticipation
```
