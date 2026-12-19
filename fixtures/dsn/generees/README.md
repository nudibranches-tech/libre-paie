# DSN générées par libre-paie (fictives)

> **FICTIF : aucune donnée réelle.** Envois d'**essai** (`S10.G00.00.005 = 01`). Ne jamais les
> déposer sur net-entreprises.fr.

Ces fichiers sont produits par `crates/paie-dsn/tests/generation.rs` à partir des bulletins de
référence du moteur (`tests/golden/cas/`) et des données fictives de
`crates/paie-dsn/tests/donnees/`. Le test les compare octet pour octet ;
`DSN_REGENERER=1 cargo test -p paie-dsn --test generation` les réécrit.

| Fichier | Bulletins |
|---|---|
| `deux-salaries-2026-12.dsn` | cas 01 (cadre au forfait jours) et 02 (ETAM au SMIC), décembre 2026 |
| `01-…`, `02-…`, `03-…`, `04-…`, `07-…`, `08-…`, `10-…` | un cas de référence chacun |

Les montants sont ceux du moteur ; les codes viennent de la table
`crates/paie-dsn/donnees/correspondance-P27V01.toml`, **non validée** (revue juridique à faire).

Identifiants : SIREN 999999980 et 999999964 absents de l'annuaire public
(`recherche-entreprises.api.gouv.fr`, requêtes « 999999980 » et « 999999964 », 0 résultat le
2026-12-19 ; à l'inverse, 999999972 et 999999998 y existent et sont donc proscrits) ; NIR de la
commune 999 de Paris, qui n'existe pas. Les identifiants d'organismes (Urssaf Île-de-France
78861779300013, groupe de protection sociale 77568291700015) sont publics, ceux de la table des
organismes de la norme.

## Oracle DSN-Val (local, hors CI)
DSN-Val 2027.1.0.6, mode batch `-nc`, le 2026-12-19 : **0 anomalie** sur les huit fichiers
(procédure : `docs/dsn/depot.md`, §3). Le relevé complet est consigné dans la PR de livraison.
