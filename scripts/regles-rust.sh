#!/usr/bin/env bash
# Compile les règles Catala de `regles/` en Rust avec le backend de `catala-rust/` (ADR-0003),
# vers `crates/paie-regles/src/gen/`.
#
# Usage : scripts/regles-rust.sh generer   réécrit crates/paie-regles/src/gen/ (just regles-gen)
#         scripts/regles-rust.sh derive    régénère dans un dossier temporaire et compare au code
#                                          commité ; échoue au moindre écart (just regles-derive)
#
# Chaîne Catala (échec fermé : sans elle, le script ÉCHOUE, il ne passe jamais en silence) :
#   - CI : CATALA_TOOLCHAIN (OPAMROOT figé, en lecture seule) et CATALA_SWITCH (défaut : default) ;
#   - développement : OPAMROOT et OPAMSWITCH (défaut : default).
# Rien n'est écrit dans la chaîne ni dans `catala-rust/` : le greffon est construit dans une copie
# temporaire. Le code engendré est formaté par le rustfmt du dépôt (rust-toolchain.toml, rustfmt.toml),
# pour que `cargo fmt --check` et le contrôle de dérive voient les mêmes octets.
#
# Codes de sortie : 0 succès ; 1 dérive ; 2 chaîne absente ou génération en échec.
set -euo pipefail

mode="${1:-}"
case "$mode" in generer | derive) ;; *)
  echo "usage : $0 generer|derive" >&2
  exit 2
  ;;
esac

racine="$(cd "$(dirname "$0")/.." && pwd)"
dest="$racine/crates/paie-regles/src/gen"

if [ -n "${CATALA_TOOLCHAIN:-}" ]; then
  opamroot="$CATALA_TOOLCHAIN"
  switch="${CATALA_SWITCH:-default}"
elif [ -n "${OPAMROOT:-}" ]; then
  opamroot="$OPAMROOT"
  switch="${OPAMSWITCH:-default}"
else
  echo "ÉCHEC : chaîne Catala absente (ni CATALA_TOOLCHAIN ni OPAMROOT n'est défini)" >&2
  exit 2
fi
[[ "$switch" =~ ^[A-Za-z0-9_.+-]+$ ]] || {
  echo "ÉCHEC : nom de switch invalide : $switch" >&2
  exit 2
}
bin="$opamroot/$switch/bin"
for outil in catala clerk dune; do
  [ -x "$bin/$outil" ] || {
    echo "ÉCHEC : $outil introuvable dans $bin" >&2
    exit 2
  }
done
version="$("$bin/catala" --version)"
[ "$version" = "1.3.2" ] || {
  echo "ÉCHEC : Catala $version, le backend est figé sur 1.3.2 (ADR-0003)" >&2
  exit 2
}
export OPAMROOT="$opamroot" OPAMSWITCH="$switch" OPAMNOSELFUPGRADE=1 OPAMCOLOR=never
export PATH="$bin:$PATH"

# Modules dans l'ordre de clerk.toml (cible `regles`) ; un module = un fichier `<dossier>/<nom>.catala_fr`.
modules=$(python3 -I -B -c '
import sys, tomllib
conf = tomllib.load(open(sys.argv[1], "rb"))
(cible,) = [t for t in conf["target"] if t["name"] == "regles"]
print(" ".join(m.lower() for m in cible["modules"]))
' "$racine/regles/clerk.toml")

travail="$(mktemp -d)"
trap 'rm -rf "$travail"' EXIT
cp -r "$racine/catala-rust/plugin" "$travail/plugin"
rm -rf "$travail/plugin/_build"
(cd "$travail/plugin" && dune build --root . ./rust.cmxs) >"$travail/dune.log" 2>&1 || {
  cat "$travail/dune.log" >&2
  echo "ÉCHEC : construction du greffon" >&2
  exit 2
}
mkdir "$travail/regles" "$travail/sortie"
for d in legal syntec conges; do cp -r "$racine/regles/$d" "$travail/regles/$d"; done
cd "$travail/regles"
printf '[project]\ninclude_dirs = ["legal", "syntec", "conges"]\n' >clerk.toml
clerk start >"$travail/clerk.log" 2>&1 || {
  cat "$travail/clerk.log" >&2
  echo "ÉCHEC : clerk start" >&2
  exit 2
}
for m in $modules; do
  src=""
  for d in legal syntec conges; do [ -f "$d/$m.catala_fr" ] && src="$d/$m.catala_fr"; done
  [ -n "$src" ] || {
    echo "ÉCHEC : source du module $m introuvable" >&2
    exit 2
  }
  catala rust --plugin-dir "$travail/plugin/_build/default" -I legal -I syntec -I conges \
    "$src" -o "$travail/sortie/$m.rs" || {
    echo "ÉCHEC : génération de $m" >&2
    exit 2
  }
done
(cd "$racine" && rustfmt --edition 2024 --config-path rustfmt.toml "$travail"/sortie/*.rs)

if [ "$mode" = generer ]; then
  rm -rf "$dest"
  mkdir -p "$dest"
  cp "$travail"/sortie/*.rs "$dest/"
  echo "code engendré : $(ls "$dest" | wc -l) modules dans crates/paie-regles/src/gen/"
else
  if diff -ru "$dest" "$travail/sortie" >"$travail/diff" 2>&1; then
    echo "pas de dérive : crates/paie-regles/src/gen/ correspond à regles/"
  else
    head -n 80 "$travail/diff" >&2
    echo "DÉRIVE : crates/paie-regles/src/gen/ ne correspond pas à regles/ ; lancer « just regles-gen »" >&2
    exit 1
  fi
fi
