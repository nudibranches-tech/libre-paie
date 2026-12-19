#!/usr/bin/env bash
# Teste le contrôle de dérive de scripts/regles-rust.sh : sans chaîne Catala il ÉCHOUE (code 2) ;
# sur une copie dont un fichier engendré est modifié il ÉCHOUE (code 1) ; sur la copie intacte il passe.
set -euo pipefail
racine="$(cd "$(dirname "$0")/.." && pwd)"
copie="$(mktemp -d)"
trap 'rm -rf "$copie"' EXIT
mkdir -p "$copie/scripts" "$copie/catala-rust" "$copie/crates/paie-regles/src"
cp "$racine/scripts/regles-rust.sh" "$copie/scripts/"
cp -r "$racine/catala-rust/plugin" "$copie/catala-rust/plugin"
cp -r "$racine/regles" "$copie/regles"
cp -r "$racine/crates/paie-regles/src/gen" "$copie/crates/paie-regles/src/gen"
cp "$racine/rustfmt.toml" "$copie/"

code=0
env -u CATALA_TOOLCHAIN -u OPAMROOT "$copie/scripts/regles-rust.sh" derive >/dev/null 2>&1 || code=$?
[ "$code" = 2 ] || { echo "ÉCHEC du test : sans chaîne Catala, code $code au lieu de 2" >&2; exit 1; }

"$copie/scripts/regles-rust.sh" derive >/dev/null || { echo "ÉCHEC du test : la copie intacte dérive" >&2; exit 1; }

printf '\npub const TAUX_AJOUTE_A_LA_MAIN: &str = "0.069";\n' >>"$copie/crates/paie-regles/src/gen/nets.rs"
code=0
"$copie/scripts/regles-rust.sh" derive >/dev/null 2>&1 || code=$?
[ "$code" = 1 ] || { echo "ÉCHEC du test : un littéral ajouté à la main dans src/gen/ n'est pas vu (code $code)" >&2; exit 1; }
echo "test du contrôle de dérive : OK (refus sans chaîne, refus d'un littéral ajouté à la main dans src/gen/, copie intacte acceptée)"
