# ADR-0008 : `Montant` en centimes entiers, arrondis nommés et types de base gelés

- Statut : acceptée, révisée après revue indépendante
- Contexte : `paie-types` est le contrat gelé du domaine (ADR-0005). Les règles de droit sont calculées par `catala-runtime` en rationnels exacts (ADR-0003).

## Décision

### `Montant`
- `Montant` est un **entier `i64` de centimes d'euro**, dans un type nouveau. Pas de flottant.
- Il ne représente **que des montants arrondis au centime** : lignes de bulletin, cumuls, montants déclarés. Il ne sert jamais de valeur intermédiaire.
- Toutes les opérations sont **vérifiées** (`checked_*`) ; aucune surcharge d'opérateur. Un dépassement est une erreur.
- Texte : virgule décimale en sortie (`12,05`). Grammaire d'entrée : `-? entier ( [,.] 1 à 2 chiffres )?` ; l'entier est `0` ou ne commence pas par `0`. Sont refusés : `12,`, `12.`, `007`, `+3`, `-0`, les espaces. `i64::MIN` (`-92233720368547758,08`) fait l'aller-retour.
- JSON : l'entier de centimes. Limite : au-delà de 2^53 centimes (environ 90 billions d'euros), JavaScript perdrait en précision ; sans objet pour une paie.

### Calcul intermédiaire : uniquement dans Catala
- Les calculs intermédiaires restent dans les **décimaux exacts (rationnels) de `catala-runtime`** et **ne sortent jamais du moteur**. Il n'y a pas d'arithmétique décimale concurrente : `rust_decimal` n'est pas utilisé pour calculer. Il pourra servir à *lire* le référentiel s'il est vérifié que la valeur est exacte (au plus 12 décimales, partie entière dans les 28 chiffres significatifs) ; chaque emploi sera justifié dans l'ADR concernée.

### Arrondi
- Dans `regles/`, l'**arrondi implicite de Catala sur `argent × décimal` est interdit**. On calcule en `décimal`, puis on passe à l'argent par une **fonction d'arrondi nommée et sourcée** (par exemple `arrondi_centime_plus_proche`, pour la règle d'arrondi au centime de chaque cotisation).
- Côté Rust, `ModeArrondi` est un `enum` **sans `Default`** (`PlusProcheDemiHorsZero`, `VersZero`, `VersMoinsInfini`, `VersPlusInfini`). Le code qui l'emploie cite la source qui impose le mode.
- Conversions vers `Montant`, toutes **vérifiées** :
  - `Montant::depuis_centimes_larges(i128)` : l'argent Catala (entier en précision arbitraire) ; erreur si débordement ;
  - `Montant::depuis_rationnel_exact(n, d)` : erreur `FractionDeCentime` s'il reste une fraction de centime ;
  - `Montant::depuis_rationnel_arrondi(n, d, mode)` : arrondi explicite.
- Contrôle : ligne de revue `checklist-revue.d/arrondi-catala.md`. Un contrôle automatique n'est pas faisable par simple analyse lexicale : `scripts/controle_arrondis.py` (`just arrondis`) demande au compilateur Catala la forme typée de chaque fichier de `regles/` et refuse hors du module `Arrondis` (liste blanche : `legal/arrondis.catala_fr`) toute opération qui produit de l'argent à partir d'un non-argent (`argent de …`) ou qui arrondit de l'argent : `argent × décimal`, `argent / décimal`, `argent / entier`, `arrondi de <argent>`, `entier de <argent>` et les fonctions d'arrondi de la bibliothèque standard (`Argent.troncature`, `arrondi_*`). Seules des opérations exactes sur l'argent sont permises (liste blanche d'opérateurs). Périmètre : tout `regles/**` suivi par git (casse et profondeur quelconques) et ce qui en est atteignable par import ; un import qui sort de `regles/` est refusé. `catala-rust/` est un projet Catala distinct (Apache-2.0) dont le corpus de test contient des arrondis implicites, puisqu'il teste que le backend les reproduit : il n'est pas soumis à la règle. Sont refusés dans tout le dépôt : les liens symboliques suivis, les chemins qui ne diffèrent que par la casse, les fichiers suivis sous un répertoire de build et tout `clerk.toml` hors d'une liste fermée (seul `regles/clerk.toml` est admis, à la casse près, avec un contenu figé : clés, valeurs et noms de modules ; un `clerk.toml` de `catala-rust/` exigerait de l'ajouter au script). Limites : un arrondi écrit dans `Arrondis` lui-même n'est vérifié que par la revue ; un `> Inclusion` d'un fichier hors `.catala_*` n'est pas typé.

### Identifiants et période
- `CabinetId`, `DossierId`, `EtablissementId` : types distincts autour d'un UUID, sans conversion croisée ; un doctest `compile_fail` prouve qu'on ne les confond pas en Rust. Le crate ne génère jamais d'UUID (l'aléa est un effet, en bordure).
- **Limite** : à la frontière JSON ou SQL, un UUID de cabinet se désérialise sans erreur en `DossierId`, et l'UUID nul est accepté. Le typage ne protège qu'en Rust ; l'étanchéité repose sur la RLS et les tests `tenant_*` (ADR-0005).
- `Periode` : année 1900 à 9999, mois 1 à 12, écrite `AAAA-MM`, ordonnée chronologiquement.

## Pourquoi un entier de centimes
Un montant affiché, stocké ou déclaré est toujours au centime : l'entier représente exactement cet ensemble, sans état invalide (ni NaN, ni troisième décimale). Garder les valeurs sous le centime hors du contrat gelé impose d'arrondir explicitement avant de produire un `Montant`.

## Conséquences
- Plage : ± 92 233 720 368 547 758,07 €.
- Modifier ces types exige une révision numérotée du contrat.

> Note (ADR-0009 révision 2) : le référentiel ne passe plus par `rust_decimal`. Ses valeurs sont des rationnels exacts, du même type que `catala-runtime`. Toute mention de `rust_decimal` pour lire le référentiel est sans objet.
