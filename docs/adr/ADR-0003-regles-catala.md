# ADR-0003 : règles en Catala, compilées par notre backend Catala → Rust

- Statut : acceptée, amendée (§3 : l'oracle est le banc `clerk_rust.py`)
- Contexte : Catala 1.3.2 est sous Apache-2.0 et n'a pas de backend Rust. Il a des greffons de backend : celui de Python fait 62 lignes et s'appuie sur `scalc/to_python.ml`, qui en fait 947. Son runtime Python fait environ 1 200 lignes.

## Décision
1. Les règles de droit sont écrites en **Catala littéraire** (`regles/*.catala_fr`) : le texte de loi est cité, et le code le suit directement. Les paramètres chiffrés ne sont **pas** dans Catala : ils viennent du référentiel (ADR-0007).
2. Les règles sont compilées par **notre backend Catala → Rust**, développé dans ce dépôt (`catala-rust/`, sous Apache-2.0). Il comprend deux parties :
   - un greffon OCaml qui traduit l'IR `scalc` en Rust ;
   - la crate `catala-runtime` : décimaux exacts, montants, dates et durées, logique par défaut (exceptions) et positions de source.

   Le backend est figé sur une version précise de Catala.
3. **Oracle** : à chaque CI, le banc `catala-rust/scripts/clerk_rust.py` compare le backend à l'interpréteur Catala. En 1.3.2, `clerk test --backend rust` n'existe pas, car les backends de `clerk` y sont codés en dur : c'est ce banc qui fait foi. Il compile chaque test avec `--autotest`, ce qui injecte en assertions les sorties calculées par l'interpréteur, puis l'exécute. Il compare aussi l'issue de chaque test, succès ou classe d'erreur, avec `catala interpret`. Le code Rust engendré et l'interpréteur doivent donner exactement les mêmes résultats sur tout `tests/golden/` et sur les règles de `regles/`.
4. **Repli d'urgence uniquement** : le backend C officiel, appelé par FFI depuis un processus worker, déjà démontré lors de la recherche préalable. On ne l'active que si le backend Rust n'est pas prêt pour une paie réelle à date fixe. Ce choix se décide dans une ADR datée, puis on revient au backend Rust.
5. OCaml n'existe que dans la chaîne de build, figée dans une image de CI. Il n'y en a jamais en production.

## Conséquences
- Aucun `unsafe` dans le chemin nominal : le code Rust est généré, en Rust sûr.
- Proposer le backend à l'Inria pour qu'il soit maintenu en amont est une action humaine, hors dépôt (`type:action-humaine`).
- Une montée de version de Catala suit sa propre PR, et tout le corpus est rejoué.
