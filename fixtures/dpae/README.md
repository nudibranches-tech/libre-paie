# Signalement DPAE (DSN nature 10, norme P27V01) : catalogue et fixtures

> **FICTIF : aucune donnée réelle.** SIREN, SIRET, NIR, numéros techniques, noms, adresses,
> coordonnées et dates sont inventés.

## Sources du catalogue (`P27V01/`)

Mêmes documents officiels que le catalogue de la DSN mensuelle (`fixtures/dsn/P27V01/README.md`),
lus pour la **nature de déclaration 10** :

| Document | Référence | sha256 |
|---|---|---|
| Cahier technique NEODeS | CT2027.1.3 du 06/11/2026 : §5.7 (signalement DPAE), §8 page 125/370 (arborescence), contrôles des rubriques | `29ece64483b0ffd5b5b88803d64230c65cef9fbaa2270c2a832adb850551865e` |
| Tableur des types et contrôles | `dsn-datatypes-CT2027.xlsx`, norme P27V01, révision 20261203 | `c3a25368ecfec05295c64501d15d7797c0f8b8f8d324bfd390be124e12d5ab2a` |
| Tableau des usages | `dsn-tableau-des-usages-CT2027.1.xlsx`, colonne « 10 » | `311d42b780f46fb46cb7fc19acb93db0163a8929918c78bd6c72703f067b0c3a` |

Consultés le 2026-12-20. Ces documents ne sont pas versionnés : leurs mentions légales disent
« tous droits réservés ». Seules des **données factuelles** sont reprises (codes, types, longueurs,
formats, cardinalités, usages, identifiants de contrôles) ; aucun texte du cahier n'est recopié.

| Fichier | Contenu |
|---|---|
| `P27V01/blocs.toml` | 10 blocs du modèle DPAE et leurs cardinalités (arborescence du cahier, parents recoupés avec le tableur). |
| `P27V01/rubriques.toml` | 178 rubriques de ces blocs et leur usage en nature 10 (O, C, I). |
| `P27V01/types.toml` | 127 types : nature, longueurs, expression, codes d'énumération. |
| `P27V01/controles.toml` | 141 contrôles portés par une rubrique admise en nature 10 (identifiant, type, bloquant). |
| `P27V01/outils/extraire_catalogue_dpae.py` | Régénère les quatre fichiers depuis les tableurs (`python3 -I`, `openpyxl`, sortie déterministe vérifiée deux fois). |
| `P27V01/outils/deriver_invalides.py` | Dérive les fixtures invalides du cas de référence CDI. |

Le traitement de chaque contrôle par le validateur natif est dans
`crates/paie-dpae/donnees/traitement-controles-P27V01.toml`.

## Fixtures

- `generees/` : cas de référence produits par `paie-dpae` et figés (`tests/generation.rs` ;
  `LP_REGENERER_FIXTURES=1` les réécrit, à relire avant de commiter).
- `synthetique/` : douze fixtures invalides dérivées du CDI (une altération chacune), cinq fixtures
  de part et d'autre de la borne des six mois de `S21.G00.40.082/CCH-12` dérivées du CDD, et
  `attendus.toml` (codes relevés sur DSN-Val, écarts assumés).

## Oracle DSN-Val (local, hors CI)

DSN-Val 2027.1.0.6, mode batch `-nc` (procédure : `docs/dsn/depot.md`, §3), relevé du 2026-12-20 :

| Fichier | sha256 (16 premiers) | Anomalies |
|---|---|---|
| `generees/dpae_cdi.dsn` | `e2b7c0c516a4810d` | 0 |
| `generees/dpae_cdd_ntt_etranger.dsn` | `72505946e386a216` | 0 |
| `generees/dpae_cdi_medecine_interne.dsn` | `299303adb15c58a5` | 0 |
| `synthetique/*.dsn` | voir `attendus.toml` | codes bloquants relevés |
| `synthetique/limite_cdd_sans_essai_1101_1007.dsn` | `593cc1f913bba8e0` | 0 |
| `synthetique/limite_cdd_sans_essai_1101_1107.dsn` | `a235cee640bb380f` | 0 (le natif refuse : borne d'attente) |
| `synthetique/invalide_cdd_sans_essai_1101_1407.dsn` | `882d6c92d03d3294` | 1 (`S21.G00.40.082/CCH-12`) |
| `synthetique/limite_cdd_sans_essai_0103_3108.dsn` | `cf65e2ec3f8ec192` | 0 |
| `synthetique/invalide_cdd_sans_essai_0103_0109.dsn` | `012135e3c14b1f8e` | 1 (`S21.G00.40.082/CCH-12`) |

Constats sur DSN-Val en nature 10 : il ne contrôle pas le délai légal de la déclaration ; il ne
lève pas `S20.G00.07.004/CCH-11` (contact de type 17 si et seulement si médecine du travail
interne), que le validateur natif applique selon le cahier ; il lève `S21.G00.30.009/CCH-12` quand
le salarié n'a aucune adresse (le générateur exige donc une adresse).

## Identifiants fictifs

SIREN `999999980` et `999999964`, SIRET `99999998000017` et `99999996400011` : absents de
l'annuaire public des entreprises (`recherche-entreprises.api.gouv.fr`, requêtes sur chacun de ces
numéros et sur `99999998000012` et `99999996400010`, 0 résultat le 2026-12-20). NIR de la
commune 999 de Paris, qui n'existe pas. Numéro technique temporaire formé du SIREN fictif.
`999999981` et `00018` sont des cas négatifs à clé de Luhn fausse, attribuables à personne.
Courriels du domaine réservé `.invalid`.
