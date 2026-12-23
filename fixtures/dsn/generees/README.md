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
`crates/paie-dsn/donnees/correspondance-P27V01.toml`, **non validée** (revue juridique à faire) ;
les taux de ventilation (CTP 100, 635 et 430) viennent de `referentiel/securite-sociale/`, eux
aussi non validés. Ces fichiers sont des **instantanés du générateur** : seuls les cas recalculés à
la main par la revue juridique (cotisations du salarié ETAM, agrégats de `deux-salaries-2026-12`)
ont un attendu indépendant, ainsi que le montant net versé (`S21.G00.50.004`) du cadre et de
l'ETAM (test `regle_dsn_montant_net_verse_avant_pas`).

## Limites connues
- Données déclaratives libres, non liées à la paie scellée : heures rémunérées
  (`S21.G00.53.002`, arrondies par le test lui-même, 151,67 → 152), quotités du contrat et
  ancienneté (`S21.G00.86`). Le générateur les recopie sans les recouper avec le bulletin.
- Non déclarés, faute d'être calculés par le moteur : formation professionnelle, taxe
  d'apprentissage. Préalable à tout envoi réel.
- Prévoyance et frais de santé déclarés à des organismes de test de la table publique des
  sociétés d'assurance de la norme (`A10101`, `A10102`, « assureur test pour les éditeurs »),
  contrats aux références inventées (`crates/paie-dsn/tests/donnees/`), taux des contrats fictifs
  de `tests/golden/contrats-psc.toml` ; forfait social sous le CTP 479. Les montants de la
  complémentaire et du forfait social des cas 02, 10 et 01 + 02 ont un attendu indépendant
  (`regle_dsn_protection_sociale_complementaire_et_forfait_social`). La CSG et la CRDS déclarées comprennent les contributions patronales ; le montant net versé
  retire la part patronale de santé.
- Activité (`S21.G00.53`) : rattachée à la rémunération de type 002 ; le contrôle natif
  `S21.G00.53.001/CCH-11` lève aussi une activité **sans unité** hors du type 002, lecture plus
  stricte que DSN-Val (qui ne lève rien quand `S21.G00.53.003` est absente).

Identifiants : SIREN 999999980 et 999999964 absents de l'annuaire public
(`recherche-entreprises.api.gouv.fr`, requêtes « 999999980 » et « 999999964 », 0 résultat le
2026-12-19 ; à l'inverse, 999999972 et 999999998 y existent et sont donc proscrits) ; NIR de la
commune 999 de Paris, qui n'existe pas. Les identifiants d'organismes (Urssaf Île-de-France
78861779300013, groupe de protection sociale 77568291700015) sont publics, ceux de la table des
organismes de la norme. Les cas négatifs des contrôles (`crates/paie-dsn/tests/cas-controles/`)
emploient aussi `999999981`, `999999999`, `123456789` et des SIRET `1234567890001x` : leur clé de
Luhn est **fausse**, ils ne sont donc attribuables à personne. L'annuaire public renvoie pourtant
une fiche vide pour `999999999` et `123456789` : ce sont des cas négatifs à clé fausse, jamais des
identifiants à réemployer dans un cas valide.

## Oracle DSN-Val (local, hors CI)
DSN-Val 2027.1.0.6, mode batch `-nc`, relancé le 2026-12-19 après le rattachement de l'activité à
la rémunération 002, le lieu de naissance en toutes lettres, l'identifiant PAS réservé au type 01
la lecture des taux de ventilation dans le référentiel et le montant net versé avant prélèvement
à la source, le 2026-12-20 après la protection sociale complémentaire (assiette de la CSG,
net fiscal et net versé), puis le 2026-12-23 après la déclaration de la complémentaire et du
forfait social (blocs 15, 70, 78 base 31, 79, 81 code 059, base 05, code 071, CTP 479) :
**0 anomalie** sur les huit fichiers ; trois témoins altérés à la main (organisme inconnu, base 31
non nulle, affiliation inexistante) sont bien levés par DSN-Val
(procédure : `docs/dsn/depot.md`, §3). Le relevé par fichier (empreinte, nombre d'anomalies) est
joint à la PR.
