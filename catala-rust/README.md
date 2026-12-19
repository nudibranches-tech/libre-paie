# catala-rust : backend Catala → Rust

Ce répertoire contient le backend qui compile les règles de droit écrites en
[Catala](https://catala-lang.org) (Inria) en **Rust sûr**, sans `unsafe`. Il
est figé sur **Catala 1.3.2** et publié sous **Apache-2.0** (voir `LICENSE`),
la licence de Catala, pour pouvoir être reversé en amont.

```
catala-rust/
├── plugin/          greffon OCaml : IR scalc → Rust (to_rust.ml, rust.ml)
├── runtime/         crate catala-runtime : nombres exacts, dates, logique par défaut, erreurs
├── stdlib/          crate catala-stdlib : bibliothèque standard Catala compilée en Rust
│   ├── src/gen/       engendré par scripts/generer-stdlib.sh (ne pas modifier)
│   └── src/internal/  modules externes *_internal, écrits à la main
├── exemples/paie/   module de paie de démonstration, appelé depuis des tests Rust
└── scripts/         génération, et banc de test différentiel contre l'interpréteur
```

`catala-rust/` a son propre workspace cargo. Il sera rattaché au workspace
racine dans une PR séparée.

## Résultats

Banc : `scripts/clerk_rust.py` sur le répertoire `tests/` du dépôt Catala
(commit `a7142e8`). Chaque test est compilé en Rust avec `--autotest`, donc
avec une assertion par valeur de sortie calculée par l'interpréteur, puis
exécuté. Le banc exécute aussi l'interpréteur et compare les deux issues.

**Tests `#[test]` (ce que compte `clerk test --backend …`)** : 151 fichiers,
213 champs d'application.

| Issue | Nombre |
|---|---|
| Rust et interpréteur réussissent, mêmes sorties | **203** |
| Désaccord entre Rust et l'interpréteur | **0** |
| Non compilé en Rust (modules externes utilisateur, voir plus bas) | 6 |
| Refusé par l'interpréteur 1.3.2 lui-même (syntaxe postérieure à 1.3.2, type privé) | 4 |

Soit **203 sur 209** des tests que Catala 1.3.2 sait exécuter.

**Avec `--test-scope`** : le banc rejoue aussi les champs d'application des
commandes `$ catala test-scope X` des blocs `catala-test-cli`. Ce sont les tests
historiques de Catala, et beaucoup d'entre eux attendent une erreur à
l'exécution. Le détail, test par test, est dans `RESULTATS.md`.

Avec `--test-scope` : 231 fichiers, 307 champs d'application.

| Issue | Nombre |
|---|---|
| Rust et interpréteur réussissent, mêmes sorties | **214** |
| Rust et interpréteur échouent avec la même erreur | **26** (DateError 8, AssertionFailed 4, Conflict 3, DivisionByZero 3, UncomparableValues 3, NoValue 2, ListEmpty 1, NotSameLength 1, Impossible 1) |
| Désaccord | **0** |
| Non compilé en Rust (les 6 mêmes modules externes) | 6 |
| Refusé par l'interpréteur 1.3.2 (tests `bad/` d'erreurs de typage ou de syntaxe, entrées JSON, modules externes absents) | 61 |

Soit **240 sur 246** des tests que Catala 1.3.2 sait exécuter.

Une erreur « attendue » ne compte comme un accord que si Rust et l'interpréteur
échouent avec la même classe d'erreur : `Conflict`, `NoValue`,
`DivisionByZero`, `DateError`, `ListEmpty`, `NotSameLength`,
`UncomparableValues`, `Impossible` ou `AssertionFailed`.

Le code engendré pour l'ensemble de la suite passe `cargo clippy` sans
avertissement. Les lints désactivés sont listés en tête de chaque fichier
engendré : ils concernent tous la forme du code produit (`needless_return`,
`redundant_clone`, `type_complexity`…), pas sa sémantique.

## Ce qui n'est pas pris en charge

| Construction | État |
|---|---|
| Modules **externes** utilisateur (`> Module X external`, implémentés en OCaml, C ou Python) | **Non pris en charge.** Erreur explicite au moment de la génération. Les modules externes de la bibliothèque standard (`*_internal`) sont réécrits à la main en Rust. Il faudra une convention pour les externes Rust. |
| Types abstraits (`TAbstract`) | Non pris en charge (erreur explicite). |
| Lecture de JSON (`ValueFromJson`, entrées `--input`) | Non pris en charge (erreur explicite). |
| Traces d'exécution (`--trace`) | Ignorées : `begin_trace`/`end_trace` ne produisent rien. |
| Opérateur `debug_print` (émis avant l'échec d'une assertion) | **Aucune E/S par défaut.** Une fonction dont le corps trace a une variante `<f>__trace(…, &dyn rt::PuitsTrace)` ; la fonction ordinaire l'appelle avec `rt::PuitsMuet`. Le puits est un argument, fixé à chaque appel, sans état global. Les tests engendrés par `--autotest` passent `rt::PuitsSortieErreur`, comme l'interpréteur. Limite : les appels internes d'une fonction à une autre utilisent la variante muette. |
| Conversion de clôtures | Inutile : les clôtures sont des `Rc<dyn Fn>` Rust. |
| Polymorphisme (`anything of type t`) | Pris en charge par des fonctions génériques. Les paramètres de type sont nommés d'après le nom Catala de la variable de type. Une variable de type libre dans une fonction monomorphe devient `()`, ce qui est sans effet, car sa valeur n'est jamais inspectée. |
| Définitions globales (`declaration x equals …`) | Fonctions sans argument, **recalculées à chaque lecture**, sans mémoïsation. C'est correct, car elles sont pures, mais cela peut coûter cher. |
| Fonction d'un autre module utilisée comme valeur | Par l'accesseur `<nom>__valeur()` engendré pour chaque définition. |
| `clerk test --backend rust` | **Impossible en 1.3.2** (ADR-0003 §3 amendée) : les backends de `clerk` sont codés en dur (`clerk_cli.ml`). `scripts/clerk_rust.py` fait le même travail ; voir plus bas. |
| Performances | **Non mesurées.** Le code clone ses valeurs à chaque lecture et alloue des entiers de précision arbitraire pour chaque littéral. |

Banc : avant chaque compilation, les exécutables des passages précédents sont
supprimés. Un test dont l'exécutable manque après la compilation est un échec.

Écart connu de Catala 1.3.2, reproduit volontairement : `List.sequence of a, b`
renvoie `[a; …; b-1]`. La documentation annonce une borne incluse, et les
versions suivantes de Catala l'incluent. Le runtime OCaml *installé* en 1.3.2
l'exclut ; le runtime Rust suit l'implémentation installée, qui est la référence
(test `tests/stdlib/list.catala_en`).

## Sémantique du runtime

Elle reproduit `runtime/ocaml/catala_runtime.ml` et `dates_calc.ml` tels qu'ils
sont installés avec Catala 1.3.2 :

- `integer` : `num_bigint::BigInt` ; `decimal` : `num_rational::BigRational`,
  exact ;
- `money` : nombre entier de centimes. `money × decimal` et `money / …` sont
  arrondis au centime le plus proche, la moitié s'éloignant de zéro (`round`,
  même formule que le runtime OCaml) ;
- dates et durées : algorithme de `dates_calc`. Les mois ambigus (31 janvier +
  1 mois) sont arrondis vers le bas, vers le haut, ou provoquent une erreur
  selon le mode. Comparer des durées en mois et en jours est une erreur ;
- logique par défaut : `handle_exceptions` renvoie `None` (aucune règle),
  la valeur, ou `Conflict` avec la position de chaque règle en cause ;
- dépassements de capacité : les durées et les dates sont des entiers `i64`.
  Toute opération qui peut déborder est vérifiée : addition, soustraction,
  opposé et produit de durées, ajout de jours et de mois, différence de dates,
  comparaison en mois, conversion d'un entier Catala en rang de liste ou en
  exposant. Un débordement donne l'erreur `Overflow` avec sa position, jamais
  une panique ni un résultat faux, en debug comme en release. Le runtime OCaml
  lève dans ce cas une exception non rattrapée ou calcule modulo 2⁶³. Les
  fonctions externes de la bibliothèque standard (`*_internal`) ne reçoivent
  pas de position de Catala : leurs erreurs portent `<unknown>`. L'ajout de
  jours passe par le numéro de jour grégorien, en temps constant ; une
  proptest vérifie qu'il donne le même résultat que la marche mois par mois de
  `dates_calc` ;
- les valeurs **ne sont pas `Send`** (`Rc`) : un calcul s'exécute dans un seul
  fil, et on parallélise par calculs indépendants ;
- erreurs : `Result<T, catala_runtime::Error>` (snafu). L'erreur porte la nature
  et les positions source, et le code engendré ne panique pas sur une erreur
  Catala. Le runtime et la bibliothèque standard n'utilisent ni `unwrap`, ni `expect`,
  ni `panic`, ni indexation (lints `deny`), et `unsafe_code` y est `forbid`.

## Utilisation

Prérequis : Catala 1.3.2 (`catala`, `clerk`, `dune` et la bibliothèque OCaml
`catala`), rustfmt et cargo. Les commandes peuvent être préfixées par les
variables `CATALA`, `CLERK` et `DUNE`, par exemple
`CATALA="opam exec --switch catala -- catala"`.

```sh
# Greffon
(cd plugin && dune build --root . ./rust.cmxs)

# Compiler un fichier Catala (dans un projet clerk, après « clerk start »)
catala rust --plugin-dir catala-rust/plugin/_build/default regle.catala_fr -o regle.rs

# Régénérer la bibliothèque standard et l'exemple
scripts/generer-stdlib.sh
scripts/generer-exemple.sh

# Tests Rust (runtime, exemple de paie)
cargo test --workspace && cargo clippy --workspace --all-targets

# Banc différentiel contre l'interpréteur (équivalent de clerk test --backend rust)
scripts/clerk_rust.py --travail <dossier> --rapport rapport.md [--test-scope] <répertoires ou fichiers>
```

Le code engendré dépend des crates `catala-runtime` et `catala-stdlib`. Un
module Catala `M` devient le module Rust `m` : une `struct` par structure et par
entrée ou sortie de champ d'application, une `enum` par énumération, et une
fonction `fn(MIn) -> Result<M>` par champ d'application. Les modules utilisés
sont attendus à la racine de la crate (`crate::<module>`).

## Exemple de paie

`exemples/paie/paie.catala_fr` contient un plafond de la sécurité sociale daté
(2025, 2026), la cotisation vieillesse plafonnée et déplafonnée, et une
exception pour les apprentis. `exemples/paie/tests/paie.rs` appelle la fonction
Rust engendrée et vérifie trois cas calculés à la main : 296,35 € pour 5 000 €
en 2026, 0 € pour un apprenti, et une erreur `NoValue` en janvier 2027, à la
même position source que celle donnée par l'interpréteur
(`paie.catala_fr:48.15-26`). Ce module de démonstration contient des taux en
dur. Les règles de `regles/` n'en ont pas le droit.
