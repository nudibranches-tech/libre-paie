#!/usr/bin/env bash
# Tests PostgreSQL de `paie-stockage` et du serveur (`tenant_*`, `sec_*`) contre des conteneurs jetables.
#
# Le harnais (`crates/paie-stockage/tests/pg.rs`) crée lui-même un conteneur PostgreSQL local
# (image figée par empreinte, port publié sur 127.0.0.1 seulement) et le détruit à la fin du
# processus de test, même en cas d'échec ou d'interruption. Aucune base distante n'est utilisée.
# Ce script donne au harnais l'identifiant de l'exécution, puis vérifie qu'aucun conteneur
# portant cette étiquette ne reste : un conteneur restant est supprimé et le script ÉCHOUE.
#
# Moteur : LP_TEST_PG_MOTEUR (défaut : docker ; podman convient).
# - `scripts/test-pg.sh [filtre]` (`just test-pg`) : sans moteur utilisable, ÉCHEC (code 2).
# - `scripts/test-pg.sh --si-moteur` (`just ci`) : sans moteur utilisable, les tests sont
#   ignorés avec un message explicite sur la sortie d'erreur ; jamais en silence.
#
# Arguments : transmis à `cargo test` (filtre de tests, par exemple `sec_`).
set -euo pipefail

si_moteur=0
if [ "${1:-}" = "--si-moteur" ]; then
  si_moteur=1
  shift
fi

moteur="${LP_TEST_PG_MOTEUR:-docker}"
if ! command -v "$moteur" > /dev/null 2>&1 || ! "$moteur" info > /dev/null 2>&1; then
  if [ "$si_moteur" = 1 ]; then
    echo "test-pg : IGNORÉS. Aucun moteur de conteneurs utilisable (« $moteur »)." >&2
    echo "test-pg : les tests tenant_* et sec_* de paie-stockage n'ont PAS tourné ; lancer \`just test-pg\` sur un poste avec docker." >&2
    exit 0
  fi
  echo "test-pg : moteur de conteneurs requis (« $moteur » introuvable ou arrêté) : échec." >&2
  echo "test-pg : installer docker, ou podman avec LP_TEST_PG_MOTEUR=podman." >&2
  exit 2
fi

execution="$(od -An -N8 -tx1 /dev/urandom | tr -d ' \n')"
export LP_TEST_PG_EXECUTION="$execution" LP_TEST_PG_MOTEUR="$moteur"
filtre="label=libre-paie.test-pg=$execution"

restants() {
  "$moteur" ps -aq --filter "$filtre"
}

# Filet de sécurité : si le script est interrompu, il supprime lui aussi le conteneur.
interrompu() {
  local ids
  ids="$(restants)"
  # shellcheck disable=SC2086 # liste d'identifiants
  [ -z "$ids" ] || "$moteur" rm -f $ids > /dev/null
}
trap interrompu INT TERM HUP

statut=0
cargo test -p paie-stockage --features test-pg --test pg -- "$@" || statut=$?
# Le serveur sur PostgreSQL (`crates/libre-paie/src/serveur/tests/pg.rs`) : son propre processus,
# donc son propre conteneur, portant la même étiquette d'exécution. Sans filtre, seulement eux.
if [ "$#" -eq 0 ]; then
  cargo test -p libre-paie --features test-pg --bin libre-paie -- serveur::tests::pg:: || statut=$?
else
  cargo test -p libre-paie --features test-pg --bin libre-paie -- "$@" || statut=$?
fi

# Le harnais supprime son conteneur à la fin de son processus ; on lui laisse 60 s.
for _ in $(seq 1 120); do
  [ -z "$(restants)" ] && break
  sleep 0.5
done
ids="$(restants)"
if [ -n "$ids" ]; then
  echo "test-pg : le harnais n'a pas supprimé son conteneur ($ids) : suppression forcée, échec." >&2
  # shellcheck disable=SC2086 # liste d'identifiants
  "$moteur" rm -f $ids > /dev/null
  exit 1
fi
echo "test-pg : aucun conteneur restant (exécution $execution)." >&2
exit "$statut"
