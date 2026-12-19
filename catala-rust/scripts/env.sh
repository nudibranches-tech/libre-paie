# Variables communes aux scripts de catala-rust.
# CATALA, CLERK et DUNE peuvent préfixer une commande (par exemple
# « opam exec --switch catala -- catala »).
CATALA_RUST_DIR=$(cd "$(dirname "$0")/.." && pwd)
CATALA=${CATALA:-catala}
CLERK=${CLERK:-clerk}
DUNE=${DUNE:-dune}
PLUGIN_DIR="$CATALA_RUST_DIR/plugin/_build/default"

construire_greffon() {
  (cd "$CATALA_RUST_DIR/plugin" && $DUNE build --root . ./rust.cmxs)
}

# Prépare un projet clerk vide (bibliothèque standard compilée pour
# l'interpréteur) dans le répertoire courant.
preparer_projet_clerk() {
  printf '[project]\ninclude_dirs = ["."]\n' > clerk.toml
  $CLERK start > /dev/null
}
