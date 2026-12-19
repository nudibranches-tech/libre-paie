#!/usr/bin/env bash
# Tests PostgreSQL de `paie-stockage` (`tenant_*`, `sec_*`) contre un conteneur jetable.
#
# Le harnais (`crates/paie-stockage/tests/pg.rs`) lance un conteneur PostgreSQL par exécution,
# image figée par empreinte, publié sur 127.0.0.1 seulement. Ce script lui donne l'identifiant
# de l'exécution, puis supprime à la sortie le conteneur qui porte cette étiquette, même en cas
# d'échec ou d'interruption.
#
# Moteur : LP_TEST_PG_MOTEUR (défaut : docker ; podman convient). Sans moteur utilisable, le
# script ÉCHOUE (code 2) : les tests ne sont jamais ignorés en silence.
#
# Arguments : transmis à `cargo test` (filtre de tests, par exemple `sec_`).
set -euo pipefail

moteur="${LP_TEST_PG_MOTEUR:-docker}"
if ! command -v "$moteur" > /dev/null 2>&1 || ! "$moteur" info > /dev/null 2>&1; then
  echo "test-pg : moteur de conteneurs requis (« $moteur » introuvable ou arrêté) : échec." >&2
  echo "test-pg : installer docker, ou podman avec LP_TEST_PG_MOTEUR=podman." >&2
  exit 2
fi

execution="$(od -An -N8 -tx1 /dev/urandom | tr -d ' \n')"
export LP_TEST_PG_EXECUTION="$execution" LP_TEST_PG_MOTEUR="$moteur"

nettoyer() {
  local ids
  ids="$("$moteur" ps -aq --filter "label=libre-paie.test-pg=$execution")"
  if [ -n "$ids" ]; then
    # shellcheck disable=SC2086 # liste d'identifiants
    "$moteur" rm -f $ids > /dev/null
  fi
}
trap nettoyer EXIT

cargo test -p paie-stockage --features test-pg --test pg -- "$@"
