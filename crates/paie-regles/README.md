# paie-regles

Règles de droit de `regles/` compilées en Rust par le backend de `catala-rust/` (ADR-0003).

## Décisions d'architecture
- [ADR-0003](../../docs/adr/ADR-0003-regles-catala.md) : règles en Catala, compilées par notre backend Catala → Rust.
- [ADR-0008](../../docs/adr/ADR-0008-montant-et-types-geles.md) : calculs intermédiaires dans les rationnels exacts de `catala-runtime`.

## Fait
- `src/gen/*.rs` : **code engendré et commité**, un module par module Catala de la cible `regles` de
  `regles/clerk.toml` (12 modules). Ne pas le modifier à la main.
- `just regles-gen` (`scripts/regles-rust.sh generer`) le régénère : greffon construit dans un
  dossier temporaire, `catala rust` sur chaque module, formatage par le `rustfmt` du dépôt.
- `just regles-derive` (dans `just ci`) régénère dans un dossier temporaire et compare au code
  commité ; il échoue au moindre écart et **échoue sans chaîne Catala** (`CATALA_TOOLCHAIN` en CI,
  `OPAMROOT`/`OPAMSWITCH` en développement). `scripts/test_regles_rust.sh` prouve les deux refus et
  le cas qui passe.
- `SOURCES_ENGENDREES` : texte du code engendré, pour l'empreinte de version du moteur.
- `just taux-en-dur` ne lit pas `src/gen/` (positions de source et constantes de structure) : le
  contrôle porte sur la source, `regles/`, et `regles-derive` prouve l'équivalence.

## Dépendance à `catala-runtime`
`catala-rust/` reste un workspace cargo séparé, sous Apache-2.0, pour pouvoir être reversé à
l'Inria tel quel. Cette crate en dépend **par chemin, avec une version explicite**
(`catala-runtime = { version = "0.1.0", path = … }`). Raisons :
- un paquet n'appartient qu'à un workspace : l'ajouter aux membres de la racine obligerait à
  démanteler le workspace de `catala-rust/` ;
- `cargo deny` contrôle quand même tout le graphe (licence Apache-2.0 acceptée, sources
  crates.io uniquement) ; la version explicite évite un joker de chemin ;
- les lints du workspace racine ne s'appliquent pas au runtime, qui a les siens (`unwrap`, `panic`,
  indexation interdits, `unsafe` interdit).
Conséquence : `snafu` 0.8 (runtime) et 0.9 (racine) coexistent ; `cargo deny` le signale en
avertissement.

## Pas fait
- Aucun test `regle_*` dans cette crate : les règles sont testées par `clerk test` (interpréteur et
  OCaml) et, compilées, par les bulletins de référence de `paie-moteur`.
- Le banc différentiel `catala-rust/scripts/clerk_rust.py` n'est pas encore lancé sur `regles/tests/`
  en CI.
