# paie-referentiel

Chargement, validation et résolution bitemporelle du référentiel de paramètres réglementaires datés (`referentiel/`).

## Décisions d'architecture
- [ADR-0007](../../docs/adr/ADR-0007-referentiel-bitemporel.md) : paramètres réglementaires bitemporels et sourcés.
- [ADR-0008](../../docs/adr/ADR-0008-montant-et-types-geles.md) : pas d'arithmétique décimale concurrente.
- [ADR-0009](../../docs/adr/ADR-0009-format-referentiel.md) : format du référentiel (contrat gelé), révision 2 (rationnels exacts, unicité globale, instant exact).

## Fait
- **Chargement** : `Referentiel::charge(racine)` lit tous les `*.toml` et applique les règles de l'ADR-0009, avec toutes les erreurs remontées d'un coup : domaine et nom de fichier, clés inconnues, types et unités, grammaire stricte des nombres (décimal à 12 décimales au plus, ou fraction `p/q`, sans limite de magnitude), dimensions de la clé, barèmes semi-ouverts contigus, chevauchements à `saisi_le` égal, annulations, `id` uniques, sources obligatoires, validations, statut dérivé. `Referentiel::depuis_fichiers` fait la même chose sur des fichiers déjà lus (noyau pur).
- **Résolution** : `Referentiel::resoudre(identifiant, cle, date_effet, connu_a, surcharges)` choisit d'abord la portée la plus prioritaire autorisée par `surchargeable_par`, puis applique la règle bitemporelle (effet couvrant D, `saisi_le` ≤ C, plus grand `saisi_le`), en écartant les valeurs annulées. Le statut (`validee` ou `non_validee`) est dérivé de la validation la plus récente.
- **Surcharges** `tenant` et `etablissement` : le trait `Surcharges`, que `paie-stockage` implémentera ; `SansSurcharges` pour les tests. Une panne de lecture est une erreur, jamais une liste vide.
- **Échec fermé** : `ErreurResolution` (`snafu`) distingue paramètre inconnu, clé invalide, valeur absente, valeur annulée sans antécédent, lecture ambiguë (deux entrées au même `saisi_le`), type incohérent, surcharges illisibles. Aucune valeur par défaut.
- **Instantané** : `Instantane::fige` fige des `ValeurResolue` (avec l'identifiant de valeur, la source et le statut) ; `empreinte()` est le SHA-256 d'une forme canonique documentée (`forme_canonique()`, format `libre-paie/instantane/v1`).
- **Instant exact** : `instant_exact` n'accepte qu'un horodatage RFC 3339 avec fuseau ; une date seule est refusée. L'API de résolution ne prend qu'un `OffsetDateTime`.
- **CLI** (crate `libre-paie`) : `referentiel verifier [chemin] [--statuts]`, branchée dans `just ci` (`just referentiel`) ; `referentiel resoudre <id> --effet AAAA-MM-JJ --connu <RFC 3339> [--cle d=v]`, qui refuse une date seule pour `--connu` (code 2).

## Tests
- `tests/validation.rs` : un cas positif et un cas négatif par règle de validation (port des tests Python).
- `tests/resolution.rs`, `tests/proprietes.rs` : résolution, portées, annulations, échec fermé ; propriété `proptest` contre un modèle naïf écrit indépendamment.
- `tests/instantane.rs` : forme canonique, empreinte (calculée indépendamment sur le texte), rejeu.
- `tests/regles.rs` : tests `regle_*` sur les valeurs réelles du dépôt (PMSS 2027 au 15/01/2027 connu le 18/12/2026 : 4 075 euros, arrêté du 18 novembre 2026).
- `tests/differentiel.rs` : l'oracle `scripts/verifie-referentiel.py` et ses fixtures rendent les mêmes verdicts et les mêmes statuts que la crate (exige `python3`).

## Nombres
Valeurs et bornes sont des **rationnels exacts** (`Rationnel` = `num_rational::BigRational`, même base que `catala-runtime` ; on passera au type du runtime une fois le backend catala-rust disponible). Écritures admises : décimal (12 décimales au plus) ou fraction `p/q`. Égalité numérique : `4075.00`, `4075` et `8150/2` sont identiques et ont la même empreinte (forme canonique : fraction irréductible). Les entiers sont des `BigInt`. Aucun flottant, aucune limite de magnitude.

## Pas fait
- **Évaluation d'un barème** (trouver la tranche d'une base) : la crate rend les tranches validées ; le calcul reste dans les règles Catala.
- **Test de parsing croisé** décimal Rust ↔ Catala (ADR-0009) : il suppose `catala-runtime`, absent du dépôt.
- **Contrôle des surcharges en base** : les entrées fournies par `Surcharges` ne sont pas revalidées (seul leur type l'est) ; `paie-stockage` doit appliquer le schéma de l'ADR-0009 à l'écriture.
- Aucun lien avec le moteur : `paie-moteur` ne consomme pas encore d'`Instantane`.
- Les tests `regle_*` lisent à un instant exact (18/12/2026 à 23 h, Paris). Les valeurs `non_validee` s'appuient sur la référence citée dans le fichier, relue ici mais pas revalidée sur la source primaire : seules les valeurs `validee` (PMSS) ont fait l'objet d'une revue juridique.
- Pas de fuzzing dédié : le chargeur lit des fichiers du dépôt (entrée de confiance), pas des entrées externes.
