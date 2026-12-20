# Données de démonstration du serveur

> **FICTIF : aucune donnée réelle.** Cabinets, sociétés, salariés, adresses, SIREN et SIRET sont
> inventés. Aucun NIR ni IBAN n'est stocké.

`cabinet.toml` décrit un cabinet de six dossiers employeurs. Les **entrées de paie** de chaque
salarié sont celles d'un bulletin de référence de `tests/golden/cas/` (champ `cas`), incluses
telles quelles dans le binaire : le serveur affiche donc des bulletins dont chaque montant a été
recalculé à la main, indépendamment du moteur. Le test `regle_golden_montants_affiches_par_le_controle`
le vérifie (net à payer affiché = net attendu du cas).

Chaque dossier est à la période de ses cas (de juillet 2026 à janvier 2027). Deux échecs fermés
sont montrés volontairement :

| Dossier | Ce qu'il montre |
|---|---|
| Société Exemple Alpha | l'établissement « Agence Nord » n'a pas de taux AT/MP : le calcul de DÉMO Daniel est refusé, le dossier est bloqué |
| Zêta Logiciels | janvier 2027 : `rgdu-smic-reference-horaire` n'a pas de valeur 2027 (cas 11), la résolution échoue |
| Gamma Ingénierie | saisie du mois non confirmée : le calcul n'est pas lancé, le serveur le refuse tant qu'un salarié n'est pas confirmé |

Le taux AT/MP des établissements (0,9 %) est celui des cas de référence : une valeur **fictive**,
portée au moteur comme surcharge d'établissement.

## Identifiants fictifs : preuve d'absence des registres publics

Annuaire des entreprises, API publique `recherche-entreprises.api.gouv.fr`, consultée le
**2026-12-19** (09:06 UTC) : chaque requête `GET /search?q=<identifiant>` renvoie
`total_results: 0`. Clés de Luhn correctes (SIREN sur 9 chiffres, SIRET sur 14).

| Dossier | SIREN | SIRET |
|---|---|---|
| Société Exemple Alpha (siège) | 999999980 | 99999998000017 |
| Société Exemple Alpha (Agence Nord) | 999999980 | 99999998000025 |
| Bêta Conseil | 999999964 | 99999996400011 |
| Gamma Ingénierie | 999999956 | 99999995600017 |
| Delta Studio | 999999949 | 99999994900012 |
| Epsilon Études | 999999931 | 99999993100010 |
| Zêta Logiciels | 999999923 | 99999992300017 |

`999999980` et `99999998000017` étaient déjà prouvés absents
(`fixtures/dsn/synthetique/dsn_mensuelle_syntec_minimale.explication.md`). `999999972` existe dans
l'annuaire (1 résultat) : il n'est pas utilisé. Une absence à une date donnée ne garantit pas
qu'un identifiant ne sera jamais attribué : ces données ne sont jamais transmises à un organisme.

## Saisie de démonstration et tests de saisie

Les tests de saisie (`src/serveur/saisie.rs`, `src/serveur/tests/`) et l'exemple du README de la
crate réutilisent le SIREN `999999980` et le SIRET `99999998000017` ci-dessus, déjà prouvés
absents. Le NIR fictif `180019999999940` a une clé de contrôle correcte et le département `99`
(« né à l'étranger ») ; **aucun registre public des NIR n'existe**, son absence ne peut donc pas
être prouvée par une requête. Il ne sert qu'en démonstration et en test, n'est jamais affiché
(chiffré par la clé du dossier dans le stockage PostgreSQL) et n'est jamais transmis.
