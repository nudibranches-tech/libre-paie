# ADR-0009 : format du référentiel de paramètres (contrat)

- Statut : acceptée. Contrat gelé : tout changement passe par une révision numérotée.
- Complète l'ADR-0007. Révision 1 : intègre deux revues indépendantes.
- **Révision 2** : valeurs rationnelles exactes, unicité des identifiants sur tout le référentiel, instant de connaissance exact. Origine : revue du chargeur du référentiel et besoin des paramètres d'entrée des règles (taux « deux tiers »).

## Fichier
Chaque paramètre est un fichier TOML placé dans `referentiel/<domaine>/<identifiant>.toml`. Les domaines sont : `securite-sociale`, `retraite`, `chomage`, `csg-crds`, `allegements`, `pas`, `smic`, `syntec`, `prevoyance-sante`, `conges`, `avantages`, `saisies`, `divers`. Ajouter un domaine demande une révision numérotée de cette ADR. L'identifiant s'écrit en `kebab-case` et ne change jamais.

```toml
identifiant = "minimum-conventionnel"
libelle = "Salaire minimum conventionnel mensuel Syntec"
type = "decimal"               # decimal | entier | booleen | texte | bareme
unite = "euro_par_mois"        # euro | euro_par_heure | euro_par_jour | euro_par_mois | euro_par_an | taux | heures | jours | nombre | coefficient | sans
portee = "conventionnel"       # national | conventionnel | tenant | etablissement
surchargeable_par = []         # portées qui peuvent la remplacer, ex. ["tenant", "etablissement"]
dimensions = ["idcc", "categorie", "position", "coefficient"]   # clés de sélection, dans cet ordre

[[valeur]]
id = "minimum-conventionnel-0001"          # unique, jamais réutilisé
cle = { idcc = "1486", categorie = "IC", position = "2.1", coefficient = "115" }
effet_debut = 2025-01-01                   # inclus
effet_fin = 2025-12-31                     # inclus ; absent = sans fin
publie_le = 2024-11-27                     # date de publication de la source (JO, BOSS…)
saisi_le = 2026-12-18T20:00:00Z            # date d'entrée dans le référentiel : c'est l'axe du rejeu
saisi_par = "agent:i5"
valeur = "1234.00"                         # EXEMPLE FICTIF : valeur et source inventées pour illustrer le format
[valeur.source]
reference = "EXEMPLE FICTIF"
url = "https://exemple.invalid/"
consulte_le = 2026-12-18

[[validation]]                             # avis de relecture ; une entrée de valeur n'est jamais modifiée
valeur_id = "minimum-conventionnel-0001"
relu_par = "agent:revue-juridique"         # doit être différent de saisi_par
relu_le = 2026-12-19
primaire = true                            # relu sur la source officielle
avis = "conforme"                          # conforme | non_conforme
```

Exemple exact de barème (grille fictive à 3 tranches ; pour un barème, l'entrée n'a pas de `valeur` à son niveau) :

```toml
identifiant = "exemple-bareme"
libelle = "EXEMPLE FICTIF de grille"
type = "bareme"
unite = "taux"                 # unité de la valeur de chaque tranche
unite_borne = "euro_par_mois"  # unité des bornes (obligatoire pour un barème)
portee = "national"
surchargeable_par = []
dimensions = ["territoire"]

[[valeur]]
id = "exemple-bareme-0001"
cle = { territoire = "metropole" }
effet_debut = 2027-01-01
publie_le = 2026-12-01
saisi_le = 2026-12-18T20:00:00Z
saisi_par = "agent:exemple"
[valeur.source]
reference = "EXEMPLE FICTIF"
url = "https://exemple.invalid/"
consulte_le = 2026-12-18
[[valeur.tranche]]
borne_inf = "0"
borne_sup = "1000"
valeur = "0"
[[valeur.tranche]]
borne_inf = "1000"
borne_sup = "2000"
valeur = "0.01"
[[valeur.tranche]]
borne_inf = "2000"
valeur = "0.05"
```

## Règles
- **Nombres (révision 2)** : la valeur d'un paramètre numérique est un **rationnel exact**. Deux écritures sont admises, sous forme de chaîne :
  - un décimal, qui respecte `^-?(0|[1-9][0-9]*)(\.[0-9]{1,12})?$` : sans zéro de tête, 12 décimales au plus ;
  - une fraction, qui respecte `^-?(0|[1-9][0-9]*)/[1-9][0-9]*$`, pour un texte qui fixe une proportion non décimale. Exemple : « deux tiers » s'écrit `"2/3"`, jamais `"0.666667"`.

  L'égalité est **numérique** : `"4075.00"`, `"4075"` et `"8150/2"` désignent la même valeur, et ont la même empreinte d'instantané. Il n'y a pas de limite de magnitude. L'implémentation Rust porte ces valeurs dans le type rationnel exact du runtime Catala (`catala-runtime`, rationnels à précision arbitraire). Elle n'utilise pas de décimal à précision bornée, et la conversion vers Catala est donc l'identité. Un taux s'écrit en fraction de l'unité (`"0.069"` pour 6,90 %). Aucun flottant n'est accepté. `booleen` vaut `"vrai"` ou `"faux"`. `texte` est libre.
- **Portée des fractions (révision 2)** : la forme fraction est admise pour `type = "decimal"`, ainsi que pour la `valeur` d'une tranche de barème. Elle est **refusée** pour `type = "entier"` et pour les `borne_inf` et `borne_sup` des barèmes, qui restent décimales.
- **Forme canonique (révision 2)** : pour l'égalité et pour l'empreinte d'instantané, un nombre est mis sous forme de fraction réduite, avec un dénominateur strictement positif. Il s'écrit `p/q`, ou `p` seul quand `q = 1`. Zéro s'écrit `0`, jamais `-0`. Exemples : `"4075.00"`, `"4075"` et `"8150/2"` donnent tous `4075` ; `"0.50"` donne `1/2`.
- **Taille (révision 2)** : la chaîne d'un nombre fait au plus 64 caractères, que la valeur vienne des fichiers ou d'une surcharge en base. Au-delà, la valeur est refusée (échec fermé).
- **Identifiants (révision 2)** : un `identifiant` est unique sur **tout** le référentiel, tous domaines confondus. Un `id` de valeur est unique sur tout le référentiel.
- **Instant de connaissance (révision 2)** : une lecture se fait toujours à un **instant exact** (horodatage RFC 3339 avec fuseau), jamais à une simple date. Une interface qui reçoit une date seule la refuse. Les fractions de seconde sont admises en entrée, puis tronquées à la seconde. La forme canonique, dans l'empreinte comme dans le registre, est `AAAA-MM-JJTHH:MM:SSZ` en UTC. Le calcul d'un bulletin inscrit cet instant dans le registre append-only (ADR-0005, ADR-0007), avec l'empreinte de l'instantané.
- **Dimensions** : `cle` doit renseigner exactement les `dimensions` déclarées. Exemples : FNAL selon `categorie_effectif` (`moins_de_50` ou `50_et_plus`), PAS selon `territoire`, versement mobilité selon `commune` (code INSEE).
- **Barèmes** : `type = "bareme"` impose `unite_borne`. L'entrée n'a pas de `valeur` propre : elle porte une liste `[[valeur.tranche]]` (voir l'exemple), avec des bornes **semi-ouvertes `[borne_inf, borne_sup[`**. La dernière tranche n'a pas de `borne_sup`. Les tranches sont contiguës et ne se chevauchent pas.
- **Portée** : une valeur de portée `tenant` ou `etablissement` (taux AT/MP, mutuelle) est stockée en base, dans une table sous RLS. Elle a **le même schéma** que ces fichiers (`id`, `cle`, `effet_*`, `publie_le`, `saisi_le`, `saisi_par`, `source`, validations) et se lit selon **la même règle**. Le fichier ne fait que déclarer le paramètre, avec sa valeur par défaut si la loi en fixe une. Ordre de priorité : `etablissement` > `tenant` > `conventionnel` > `national`. Seules les portées listées dans `surchargeable_par` peuvent surcharger une valeur ; la portée propre du paramètre n'a pas besoin d'y figurer. Toute autre surcharge est refusée. On choisit d'abord la portée : la plus prioritaire qui a une entrée lisible à (D, C). La règle bitemporelle s'applique ensuite à l'intérieur de cette portée. Un paramètre sans valeur à aucune portée et sans valeur par défaut fait **échouer** le calcul (échec fermé).
- **Bitemporalité** : le **rejeu** se fait sur `saisi_le`, c'est-à-dire ce que le système savait au moment du calcul. `publie_le` sert à l'analyse juridique, par exemple pour repérer une saisie tardive qui impose un rappel. La lecture « à la date D, telle que connue à l'instant C » retient, pour une `cle` donnée, l'entrée dont l'effet couvre D, dont `saisi_le` est inférieur ou égal à C et dont `saisi_le` est le plus grand.
- **Départage** : la CI refuse deux entrées qui ont la même `cle`, des effets qui se recouvrent et le même `saisi_le`.
- **Annulation** : pour annuler une entrée erronée, on ajoute une entrée qui contient seulement `id`, `annule = "<id cible>"`, `saisi_le`, `saisi_par` et `source` (le motif). Elle n'a ni `cle`, ni `effet_*`, ni `valeur`, puisqu'elle porte sur la cible entière.
  - Elle vaut pour toute lecture faite à un instant C supérieur ou égal à son `saisi_le`. Pour ces lectures, la cible est ignorée et la règle de lecture s'applique aux entrées restantes.
  - On n'annule pas une annulation. Pour rétablir une valeur, on saisit une nouvelle entrée.
  - Si plus aucune entrée ne couvre la date, la lecture échoue (échec fermé).
- **Statut** : il n'est pas stocké, il est dérivé des `[[validation]]` de la valeur.
  - Une valeur est `validee` si **sa validation la plus récente** (plus grand `relu_le`, et à date égale, la dernière du fichier) a `primaire = true`, `avis = "conforme"` et un `relu_par` différent de `saisi_par`. Sinon, y compris quand elle n'a aucune validation ou qu'un avis `non_conforme` est postérieur, elle est `non_validee`.
  - La validation ne change pas la lecture bitemporelle, qui ne dépend que de `saisi_le`. Elle ne décide que d'une chose : le bulletin peut-il être émis ? Avec une valeur `non_validee`, on peut calculer un bulletin, mais pas l'émettre (ADR-0007).
- **Catala** ne contient aucun paramètre chiffré. Les scopes reçoivent les paramètres en `input`. `paie-referentiel` les résout puis les transmet.
- **Revue** : toute modification de ce format, et toute PR qui ajoute ou change une valeur, passe une revue juridique indépendante.
- **Contrôles CI** : le schéma, la grammaire des décimaux, le statut dérivé, les dimensions, la contiguïté des barèmes, l'absence de chevauchement, la présence d'une source sur chaque valeur, et des `id` uniques.
