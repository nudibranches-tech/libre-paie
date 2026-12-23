#!/usr/bin/env bash
# Démonstration locale sur PostgreSQL : `just demo-pg`.
#
# 1. Démarre un conteneur PostgreSQL JETABLE (même image figée que le harnais de test), publié
#    sur 127.0.0.1 seulement, étiqueté `libre-paie.demo-pg`, supprimé à l'arrêt (Ctrl-C, fin du
#    script, erreur).
# 2. Le prépare comme un déploiement conforme (ADR-0016) : rôles `lp_migrations`,
#    `lp_execution` et `lp_administration` en NOINHERIT, mots de passe tirés au hasard pour
#    l'exécution, `TEMPORARY` retiré à PUBLIC.
# 3. Applique les migrations en `lp_migrations` (`libre-paie stockage migrer`).
# 4. Amorce, en superutilisateur, ce que l'application ne crée pas : le cabinet de démonstration
#    et son gestionnaire fictif (mêmes identifiants que la démonstration locale).
# 5. Lance le serveur sur http://127.0.0.1:8080/ en `LIBRE_PAIE_DEPOT=postgresql`, connecté en
#    `lp_execution` (rôle vérifié par sa liste blanche au démarrage), avec une KEK et une clé de contexte tirées au
#    hasard dans des fichiers 0600. URL et clés vivent dans un dossier temporaire 0700, supprimé à
#    l'arrêt : les données de la démonstration sont perdues avec le conteneur.
#
# Moteur : LP_DEMO_PG_MOTEUR (défaut : docker ; podman convient). Adresse : LP_DEMO_ADRESSE.
set -euo pipefail

moteur="${LP_DEMO_PG_MOTEUR:-docker}"
adresse="${LP_DEMO_ADRESSE:-127.0.0.1:8080}"
image="postgres:17@sha256:1b1eb5b6a5814539681da4115da7c68dba070af277f94e0a771b05d3b2ff4b3a"
base="libre_paie"
# Identifiants de la démonstration locale (`serveur::demo::CABINET_DEMO`, `UTILISATEUR_DEMO`).
cabinet="0d0d0d0d-0d0d-0d0d-0d0d-0d0d0d0d0d0d"
utilisateur="0d0d0d0d-0000-4000-8000-000000000001"

if ! command -v "$moteur" > /dev/null 2>&1 || ! "$moteur" info > /dev/null 2>&1; then
  echo "demo-pg : moteur de conteneurs requis (« $moteur » introuvable ou arrêté)." >&2
  echo "demo-pg : installer docker, ou podman avec LP_DEMO_PG_MOTEUR=podman ; sinon \`just demo\` (mémoire)." >&2
  exit 2
fi

alea() { od -An -N"$1" -tx1 /dev/urandom | tr -d ' \n'; }

execution="$(alea 8)"
secrets="$(mktemp -d)"
chmod 700 "$secrets"
conteneur=""

nettoyer() {
  local statut=$?
  trap - EXIT INT TERM HUP
  if [ -n "$conteneur" ]; then
    "$moteur" rm --force "$conteneur" > /dev/null 2>&1 || true
    echo "demo-pg : conteneur supprimé ($execution)." >&2
  fi
  rm -rf "$secrets"
  exit "$statut"
}
trap nettoyer EXIT INT TERM HUP

mdp_su="$(alea 16)"
mdp_roles="$(alea 16)"
conteneur="$(POSTGRES_PASSWORD="$mdp_su" "$moteur" run --detach --rm \
  --label "libre-paie.demo-pg=$execution" \
  --env POSTGRES_PASSWORD --env "POSTGRES_DB=$base" \
  --publish 127.0.0.1::5432 "$image")"
port="$("$moteur" port "$conteneur" 5432/tcp | head -n1 | sed 's/.*://')"
echo "demo-pg : PostgreSQL jetable sur 127.0.0.1:$port (conteneur ${conteneur:0:12})." >&2

psql_su() {
  "$moteur" exec -i "$conteneur" psql -X -q -v ON_ERROR_STOP=1 -U postgres -d "$base"
}

pret=0
for _ in $(seq 1 120); do
  if "$moteur" exec "$conteneur" pg_isready -q -h 127.0.0.1 -U postgres -d "$base" > /dev/null 2>&1; then
    pret=1
    break
  fi
  sleep 0.5
done
[ "$pret" = 1 ] || { echo "demo-pg : PostgreSQL ne répond pas." >&2; exit 1; }

# Rôles d'un déploiement conforme (comme le harnais `tests/commun/conteneur.rs`). Le SQL passe par
# l'entrée standard : aucun mot de passe sur une ligne de commande.
psql_su <<SQL
CREATE ROLE lp_migrations LOGIN NOINHERIT PASSWORD '$mdp_roles';
CREATE ROLE lp_execution LOGIN NOINHERIT PASSWORD '$mdp_roles';
CREATE ROLE lp_administration LOGIN NOINHERIT PASSWORD '$mdp_roles';
GRANT CREATE ON DATABASE $base TO lp_migrations;
REVOKE TEMPORARY ON DATABASE $base FROM PUBLIC;
REVOKE TEMPORARY ON DATABASE postgres FROM PUBLIC;
REVOKE TEMPORARY ON DATABASE template1 FROM PUBLIC;
SQL

umask 077
printf 'postgres://lp_migrations:%s@127.0.0.1:%s/%s?sslmode=disable\n' "$mdp_roles" "$port" "$base" > "$secrets/url-migrations"
printf 'postgres://lp_execution:%s@127.0.0.1:%s/%s?sslmode=disable\n' "$mdp_roles" "$port" "$base" > "$secrets/url-execution"
alea 32 > "$secrets/kek"
alea 32 > "$secrets/cle-contexte"
chmod 600 "$secrets/url-migrations" "$secrets/url-execution" "$secrets/kek" "$secrets/cle-contexte"

cargo build --quiet -p libre-paie
binaire="${CARGO_TARGET_DIR:-target}/debug/libre-paie"

# Conteneur jetable sur la boucle locale, sans TLS : exception explicite et nommée (refusée
# hors de la boucle locale).
env -u LIBRE_PAIE_MIGRATIONS_DATABASE_URL \
  LIBRE_PAIE_DB_TLS=desactive_boucle_locale \
  LIBRE_PAIE_MIGRATIONS_DATABASE_URL_FILE="$secrets/url-migrations" \
  LIBRE_PAIE_CLE_CONTEXTE_FILE="$secrets/cle-contexte" \
  "$binaire" stockage migrer

# Ce que l'application ne crée pas (opération d'administration) : cabinet, utilisateur, rôle.
psql_su <<SQL
SET search_path = paie;
INSERT INTO cabinet (id, denomination) VALUES ('$cabinet', 'Cabinet de démonstration (fictif)');
INSERT INTO utilisateur (id, sujet_oidc) VALUES ('$utilisateur', 'demonstration-locale');
INSERT INTO appartenance (utilisateur_id, cabinet_id, role)
  VALUES ('$utilisateur', '$cabinet', 'cabinet_gestionnaire');
SQL

# Les dossiers fictifs de la démonstration, recréés par le dépôt PostgreSQL (saisie chiffrée).
env -u LIBRE_PAIE_DATABASE_URL \
  LIBRE_PAIE_DEPOT=postgresql \
  LIBRE_PAIE_DB_TLS=desactive_boucle_locale \
  LIBRE_PAIE_DATABASE_URL_FILE="$secrets/url-execution" \
  LIBRE_PAIE_KEK_FILE="$secrets/kek" \
  LIBRE_PAIE_CLE_CONTEXTE_FILE="$secrets/cle-contexte" \
  "$binaire" stockage amorcer-demo --je-confirme-base-jetable --referentiel referentiel

echo "demo-pg : base prête ; serveur sur http://$adresse/ (Ctrl-C pour tout arrêter et supprimer)." >&2
statut=0
env -u OIDC_ISSUER_URL -u LIBRE_PAIE_DATABASE_URL \
  LIBRE_PAIE_DEPOT=postgresql \
  LIBRE_PAIE_DB_TLS=desactive_boucle_locale \
  LIBRE_PAIE_DATABASE_URL_FILE="$secrets/url-execution" \
  LIBRE_PAIE_KEK_FILE="$secrets/kek" \
  LIBRE_PAIE_CLE_CONTEXTE_FILE="$secrets/cle-contexte" \
  "$binaire" serveur --adresse "$adresse" --referentiel referentiel || statut=$?
exit "$statut"
