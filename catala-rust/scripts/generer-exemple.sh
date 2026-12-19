#!/bin/sh
# Régénère exemples/paie/src/paie.rs depuis exemples/paie/paie.catala_fr.
set -eu
. "$(dirname "$0")/env.sh"
construire_greffon
travail=$(mktemp -d)
trap 'rm -rf "$travail"' EXIT
cd "$travail"
preparer_projet_clerk
cp "$CATALA_RUST_DIR/exemples/paie/paie.catala_fr" .
$CATALA rust --plugin-dir "$PLUGIN_DIR" paie.catala_fr -o "$CATALA_RUST_DIR/exemples/paie/src/paie.rs"
rustfmt --edition 2021 "$CATALA_RUST_DIR/exemples/paie/src/paie.rs"
