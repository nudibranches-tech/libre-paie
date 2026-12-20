# Données de démonstration du serveur

> **FICTIF : aucune donnée réelle.** Cabinets, sociétés, salariés, adresses, SIREN, SIRET et NIR
> sont inventés. Aucun IBAN n'est stocké.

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

## DSN d'essai (`dsn.toml`)

Données déclaratives de chaque dossier (émetteur, contact, organismes, contrat au sens DSN, NIR),
générées une fois à partir de `cabinet.toml`, des cas de référence et des modèles de
`crates/paie-dsn/tests/donnees/`. Les NIR sont ceux de la **commune 999 de Paris**, qui n'existe
pas (les arrondissements vont de 101 à 120) : aucun NIR réel ne peut avoir cette forme. Les
organismes destinataires sont ceux des fixtures de `paie-dsn` (identifiants publics d'organismes).

| Dossier | DSN d'essai |
|---|---|
| Gamma Ingénierie | **produite** après la saisie et le calcul (cas 04 et 07) : 0 anomalie bloquante du validateur natif ; relevé DSN-Val local du 2026-12-20, hors CI : 0 anomalie (témoin : `fixtures/dsn/synthetique/invalide_nir_neuf.dsn` y lève ses 3 anomalies) |
| Société Exemple Alpha | refusée : fin de contrat (bloc S21.G00.62 hors du catalogue) au siège ; bulletin refusé (taux AT/MP) à l'Agence Nord |
| Bêta Conseil, Delta Studio | refusées : arrêt de travail, heures supplémentaires non déclarables |
| Epsilon Études | refusée : catégories d'effectif différentes dans un même établissement (cas 08 et 10) |
| Zêta Logiciels | pas de DSN : bulletin refusé (paramètre 2027 absent) |

## Congés (`conges.toml`)

Paramétrage de chaque dossier (jours ouvrés, période de référence au 1er juin, convention Syntec,
toutes les fêtes légales de 2026 et 2027 chômées) et historique rejoué au chargement : reprise de
la période précédente, par la même validation que le formulaire de l'écran 09 (une donnée invalide
fait échouer le démarrage), acquisitions mensuelles calculées par la
règle Catala de `paie-conges` (mois entiers de travail effectif, tous dans le contrat du
salarié : un mois antérieur à l'entrée ou postérieur à la sortie fait échouer le démarrage ;
référentiel connu au 2026-12-19T18:00:00Z), demandes rejouées par la machine à états. Reprises complètes d'exercice
(`reprise_exercice` : jours de droit, jours supplémentaires, jours pris, rémunérations de
référence) et dates d'ancienneté déclarées :

| Salarié | Ce qu'il montre |
|---|---|
| TEST Chloé (Gamma, cas 07) | congé validé du 12 au 16/10/2026 repris par le bulletin d'octobre : mêmes entrées, donc même bulletin, que le cas 07 (les congés du cas sont retirés, `conges_du_journal`) |
| CONGÉ Léa (Epsilon, cas 08) | congé validé du 06 au 20/07/2026 repris par le bulletin de juillet : mêmes entrées que le cas 08 ; la clôture de juillet est possible |
| EXEMPLE Alice (Alpha, cas 01) | mai 2026 acquis : 1 jour de congés d'ancienneté Syntec (5 ans révolus au 01/05/2026) |
| DÉMO Daniel (Alpha, cas 02) | entré le 01/12/2026 et décembre n'est pas clos : **aucun congé acquis** ; sa demande de janvier 2027 est acceptée avec un solde insuffisant signalé (politique du dossier) |
| PLAFOND Marc (Epsilon, cas 10) | date d'ancienneté non déclarée : l'acquisition de mai 2026 est refusée, **compteur incomplet** (échec fermé) |

L'utilisateur de la démonstration locale est gestionnaire du cabinet **et** employeur fictif de
chaque dossier, pour parcourir seul les deux niveaux de décision.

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

Pour saisir un **nouveau** dossier dans `just demo` ou `just demo-pg` (dont les six dossiers
fictifs occupent les SIREN ci-dessus, et le SIREN est unique par cabinet), le README de la crate
donne le SIREN `999999915` et les SIRET `99999991500013` et `99999991500021` (clés de Luhn
correctes). Preuve d'absence : API `recherche-entreprises.api.gouv.fr`, requêtes
`GET /search?q=<identifiant>` du **2026-12-20** (04:50 et 04:51 UTC) : `total_results: 0` pour
chacun.

## SIREN public de La Poste dans les tests

Les tests de `src/serveur/saisie.rs` (`cles_de_controle`) utilisent le SIREN **public** de La Poste,
`356000000`, et des SIRET construits sur lui (`35600000000001`, `35600000000002`) : ses SIRET
suivent une règle de contrôle propre (somme des chiffres multiple de 5) au lieu de la clé de Luhn,
et le test vérifie cette exception. Ce sont des identifiants de forme seulement : ils ne servent ni
aux données de démonstration ni à aucune saisie, et aucune donnée n'est rattachée à cette
entreprise. Les SIRET utilisés n'ont pas été vérifiés comme existants ou non : seule compte leur
clé de contrôle.

