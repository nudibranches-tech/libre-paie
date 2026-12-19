#!/bin/sh
# Régénère catala-rust/stdlib/src/gen/ depuis la bibliothèque standard de la
# version de Catala installée (1.3.2).
set -eu
. "$(dirname "$0")/env.sh"
construire_greffon
travail=$(mktemp -d)
trap 'rm -rf "$travail"' EXIT
cd "$travail"
preparer_projet_clerk
dest="$CATALA_RUST_DIR/stdlib/src/gen"
mkdir -p "$dest"
for f in _build/libcatala/*.catala_*; do
  b=$(basename "$f"); b=${b%.catala_*}
  case "$b" in *_internal) continue ;; esac
  $CATALA rust --plugin-dir "$PLUGIN_DIR" "$f" -o "$dest/$b.rs"
  sed -i 's|_build/libcatala/|stdlib/|g' "$dest/$b.rs"
done
rustfmt --edition 2021 "$dest"/*.rs
