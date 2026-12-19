#!/usr/bin/env bash
# CI interne de libre-paie (souveraineté : aucun code ne tourne sur un runner hébergé par un tiers).
#
# Usage : scripts/internal-ci.sh <numéro-de-pr> [--sha <sha40>] [--no-post] [--dry-run]
#         scripts/internal-ci.sh --nightly [--no-post]
#
# Barrière d'exécution (le dépôt est PUBLIC) : avant tout fetch et toute exécution, la PR est lue une seule
# fois (`gh api repos/<dépôt>/pulls/<n>`). Sortie 5, sans rien récupérer ni exécuter ni publier, si l'auteur
# n'est pas OWNER, MEMBER ou COLLABORATOR, ou si la tête vient d'un autre dépôt (fork). Seule exception : un
# commentaire d'un OWNER ou d'un MEMBER dont une ligne vaut exactement `CI autorisée <sha40>`, avec <sha40>
# égal à la tête courante. `--sha` : la CI ne teste que ce commit ; sortie 6 s'il n'est pas la tête.
#
# Récupère la tête de la PR dans un worktree isolé, lance les gates et publie le résultat comme statut
# de commit `internal-ci` (exigé par la protection de branche) plus un commentaire de PR.
#   - toujours : `just ci` (fmt, clippy -D warnings, tests, cargo deny, contrôle des littéraux
#     réglementaires, rejeu des bulletins de référence) ;
#   - si `catala-rust/` ou `regles/` existent : `clerk test` aussi, avec la chaîne Catala figée fournie en
#     lecture seule depuis $CATALA_TOOLCHAIN (le chemin d'un OPAMROOT figé). Son absence est un ÉCHEC dès
#     qu'un fichier `.catala_fr` existe : jamais un passage silencieux.
#   - --dry-run : affiche le plan et sort. Ne publie rien et n'exécute rien (lectures `gh pr view` et
#     `git fetch` uniquement).
#   - --nightly : mêmes gates sur la tête de `origin/main` (le code de main reste non fiable), plus
#     `cargo deny check advisories` sur une base d'avis fraîchement récupérée. Publie le statut
#     `internal-ci/nightly` et, en cas d'échec, ouvre (ou met à jour) l'issue « Échec de la CI interne
#     nocturne <date> ». À lancer depuis un timer systemd utilisateur (voir docs/dev/ci-interne.md).
#
# Modèle de confiance : le code de la PR n'est PAS fiable. Tout ce qui l'exécute (scripts de build cargo,
# proc-macros, tests, just, clerk) tourne dans un bac à sable bubblewrap sans accès aux identifiants de
# l'hôte (ni ~/.config, ni ~/.ssh, ni ~/.cargo/credentials*, ni jeton gh, ni trousseau, ni agent SSH ;
# environnement vidé). Seul ce script, hors du bac à sable, parle à GitHub.
#   1. phase de fetch (HORS bac à sable, code de confiance) : aucun manifeste de la PR n'est interprété.
#      lib/cargo_sources.py lit Cargo.lock comme donnée, télécharge chaque crate crates.io depuis l'URL fixe
#      static.crates.io, vérifie son sha256 contre le verrou et l'extrait dans un vendor ; cargo-deny récupère
#      la base d'avis avec le deny.toml de main et un manifeste synthétique.
#   2. phase de gates (bac à sable, SANS réseau)  : just ci, clerk test ; cargo --offline sur le vendor, via un
#      CARGO_HOME de confiance en lecture seule (source de remplacement `vendor`), `.cargo/` de la PR masqué.
# Risques résiduels : voir docs/dev/ci-interne.md.
#
# Variables d'environnement (hors PR, donc de confiance) :
#   CATALA_TOOLCHAIN  chemin absolu d'un OPAMROOT figé (obligatoire dès qu'il y a des .catala_fr)
#   CATALA_SWITCH     switch opam à mettre dans le PATH (défaut : default)
#   CI_RETRY_DELAYS   délais de réessai réseau, en secondes
#   CI_CRATES_URL     tests uniquement : miroir file:// des crates (défaut : https://static.crates.io/crates)
# Codes de sortie : 0 vert, 1 échec des gates, 2 usage ou configuration refusée, 3 infrastructure,
#   5 PR non autorisée (auteur ou fork), 6 SHA demandé différent de la tête.
set -uo pipefail
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/ci-retry.sh
. "$SCRIPT_DIR/lib/ci-retry.sh"

REPO="${CI_REPO:-nudibranches-tech/libre-paie}"
# Dépôt principal (pas un worktree) : journaux et caches vivent au même endroit d'où que le script tourne.
ROOT="$(cd "$(git -C "$(dirname "$0")" rev-parse --path-format=absolute --git-common-dir)/.." && pwd)"
PR="${1:?usage : internal-ci.sh <numéro-de-pr> [--sha <sha40>] [--no-post] [--dry-run] | --nightly [--no-post]}"
NIGHTLY=0; CTX="internal-ci"
if [ "$PR" = "--nightly" ]; then NIGHTLY=1; PR=nightly; CTX="internal-ci/nightly"
else [[ "$PR" =~ ^[0-9]+$ ]] || { echo "le numéro de PR doit être numérique (il nomme un répertoire supprimé par rm -rf)"; exit 2; }; fi
POST=1; DRY=0; WANT_SHA=""
shift
while [ $# -gt 0 ]; do
  case "$1" in --no-post) POST=0 ;; --dry-run) DRY=1; POST=0 ;;
    --sha) [ $# -ge 2 ] || { echo "--sha attend un SHA de 40 caractères hexadécimaux"; exit 2; }
      WANT_SHA="$2"; shift
      [[ "$WANT_SHA" =~ ^[0-9a-f]{40}$ ]] || { echo "--sha : 40 caractères hexadécimaux minuscules exigés"; exit 2; } ;;
    *) echo "argument inconnu : $1"; exit 2 ;; esac
  shift
done
[ "$NIGHTLY" = 1 ] && [ "$DRY" = 1 ] && { echo "--dry-run ne vaut que pour une PR"; exit 2; }
[ "$NIGHTLY" = 1 ] && [ -n "$WANT_SHA" ] && { echo "--sha ne vaut que pour une PR"; exit 2; }
CI_EXIT_REFUS=5; CI_EXIT_SHA=6

# Chaîne Catala : valeur fournie par l'opérateur, jamais par la PR. Validée avant tout usage.
CATALA_SWITCH="${CATALA_SWITCH:-default}"
CATALA_OK=0; CATALA_WHY=""
# Liste blanche : la chaîne doit être, après realpath, strictement sous ce préfixe fixe, appartenir à
# l'utilisateur (tout l'arbre) et n'être ni $HOME, ni un de ses ancêtres, ni sous le dépôt.
CATALA_PREFIX="${XDG_DATA_HOME:-$HOME/.local/share}/libre-paie/catala"
catala_toolchain_check() {
  local p="${CATALA_TOOLCHAIN:-}" r pr x uid
  [ -n "$p" ] || { CATALA_WHY="CATALA_TOOLCHAIN n'est pas défini"; return 1; }
  [[ "$p" =~ ^/[A-Za-z0-9_./+-]+$ ]] || { CATALA_WHY="CATALA_TOOLCHAIN : chemin absolu à caractères sûrs exigé"; return 1; }
  [[ "$CATALA_SWITCH" =~ ^[A-Za-z0-9_.+-]+$ ]] || { CATALA_WHY="CATALA_SWITCH invalide"; return 1; }
  pr="$(realpath -e -- "$CATALA_PREFIX" 2>/dev/null)" && [ -d "$pr" ] \
    || { CATALA_WHY="préfixe autorisé absent ($CATALA_PREFIX)"; return 1; }
  # Le préfixe lui-même ne doit passer par aucun lien symbolique : son chemin résolu est son chemin écrit.
  [ "$pr" = "$(realpath -s -m -- "$CATALA_PREFIX")" ] \
    || { CATALA_WHY="le préfixe autorisé passe par un lien symbolique ($CATALA_PREFIX -> $pr)"; return 1; }
  case "$(realpath -e -- "$HOME" 2>/dev/null)/" in "$pr/"*)
    CATALA_WHY="le préfixe autorisé contient \$HOME ($pr)"; return 1 ;; esac
  r="$(realpath -e -- "$p" 2>/dev/null)" && [ -d "$r" ] || { CATALA_WHY="CATALA_TOOLCHAIN n'existe pas ($p)"; return 1; }
  case "$r/" in "$pr/"?*) ;; *) CATALA_WHY="CATALA_TOOLCHAIN hors du préfixe autorisé $pr ($r)"; return 1 ;; esac
  for x in "$(realpath -e -- "$HOME" 2>/dev/null)" "$(realpath -e -- "$ROOT" 2>/dev/null)"; do
    [ -n "$x" ] || continue
    case "${x%/}/" in "$r/"*) CATALA_WHY="CATALA_TOOLCHAIN contient $x ($r)"; return 1 ;; esac
  done
  case "$r/" in "$(realpath -e -- "$ROOT")/"*) CATALA_WHY="CATALA_TOOLCHAIN est dans le dépôt ($r)"; return 1 ;; esac
  uid="$(id -u)"
  [ "$(stat -c %u -- "$pr")" = "$uid" ] && [ -z "$(find "$r" ! -user "$uid" -print -quit 2>/dev/null)" ] \
    || { CATALA_WHY="CATALA_TOOLCHAIN : tout l'arbre doit appartenir à l'utilisateur ($r)"; return 1; }
  # Garde-fou en plus de la liste blanche : aucun fichier d'identifiants reconnaissable.
  [ -z "$(find "$r" \( -name .ssh -o -name .gnupg -o -name .kube -o -name .docker -o -name .aws \
      -o -name 'id_rsa*' -o -name 'id_ed25519*' -o -name 'id_ecdsa*' -o -name .git-credentials -o -name .netrc \
      -o -name 'credentials' -o -name 'credentials.toml' -o -name 'hosts.yml' \) -print -quit 2>/dev/null)" ] \
    || { CATALA_WHY="CATALA_TOOLCHAIN contient un fichier d'identifiants ($r)"; return 1; }
  [ -x "$r/$CATALA_SWITCH/bin/clerk" ] || { CATALA_WHY="clerk introuvable dans $r/$CATALA_SWITCH/bin"; return 1; }
  CATALA_TOOLCHAIN_REAL="$r"; return 0
}
# plan <worktree|""> : renseigne WANT_CLERK, NEED_CATALA_FAIL et PLAN. Les fichiers viennent de l'arbre de la PR.
# Aucun suivi de lien symbolique : un lien dans la PR ne doit pas faire sortir le test de l'arbre.
plan() {
  local wt="$1"
  WANT_CLERK=0; HAS_CATALA_FILES=0; PLAN="just ci"; PLAN_SHORT="just ci"
  if [ -d "$wt/catala-rust" ] || [ -d "$wt/regles" ]; then WANT_CLERK=1; fi
  if [ -n "$(find "$wt" -path "$wt/.git" -prune -o -type f -name '*.catala_fr' -print -quit 2>/dev/null)" ]; then
    HAS_CATALA_FILES=1; WANT_CLERK=1
  fi
  if [ "$WANT_CLERK" = 1 ]; then PLAN="$PLAN + clerk test"; PLAN_SHORT="$PLAN_SHORT+clerk"; fi
  [ "$NIGHTLY" = 1 ] && { PLAN="$PLAN + cargo deny check advisories (base fraîche), sur main"; PLAN_SHORT="nightly: $PLAN_SHORT+advisories"; }
  return 0
}

# Barrière d'exécution : décide, sans rien récupérer ni exécuter, si le code de la PR peut tourner ici.
# Une seule lecture de la PR : la tête, la base et l'auteur viennent du même instantané.
pr_gate() {
  local j head_repo base_repo assoc auth
  j="$(retry gh api "repos/$REPO/pulls/$PR")" || exit "$CI_EXIT_INFRA"
  SHA="$(jq -r '.head.sha // ""' <<<"$j")" || exit 2
  BASE="$(jq -r '.base.ref // ""' <<<"$j")" || exit 2
  head_repo="$(jq -r '.head.repo.full_name // ""' <<<"$j")" || exit 2
  base_repo="$(jq -r '.base.repo.full_name // ""' <<<"$j")" || exit 2
  assoc="$(jq -r '.author_association // ""' <<<"$j")" || exit 2
  [[ "$SHA" =~ ^[0-9a-f]{40}$ ]] || { echo "tête de PR invalide (40 caractères hexadécimaux exigés)"; exit 2; }
  { [[ "$BASE" != -* ]] && git check-ref-format --branch "$BASE" >/dev/null 2>&1; } \
    || { echo "branche de base invalide"; exit 2; }
  [ "${base_repo,,}" = "${REPO,,}" ] || { echo "la PR ne vise pas $REPO"; exit 2; }
  if [ -n "$WANT_SHA" ] && [ "$WANT_SHA" != "$SHA" ]; then
    echo "SHA demandé ${WANT_SHA:0:12} différent de la tête ${SHA:0:12} : rien n'est lancé"; exit "$CI_EXIT_SHA"
  fi
  case "$assoc" in OWNER|MEMBER|COLLABORATOR) TRUSTED_AUTHOR=1 ;; *) TRUSTED_AUTHOR=0 ;; esac
  if [ "$TRUSTED_AUTHOR" = 1 ] && [ -n "$head_repo" ] && [ "${head_repo,,}" = "${REPO,,}" ]; then return 0; fi
  # Exception : autorisation explicite d'un OWNER ou d'un MEMBER pour CE commit (une ligne exacte).
  auth="$(retry gh api --paginate "repos/$REPO/issues/$PR/comments" \
    --jq '.[] | select(.author_association == "OWNER" or .author_association == "MEMBER") | .body')" || exit "$CI_EXIT_INFRA"
  if printf '%s\n' "$auth" | tr -d '\r' | grep -qxF "CI autorisée $SHA"; then
    echo "PR $PR : auteur $assoc, dépôt de tête « ${head_repo:-supprimé} » ; autorisée pour ${SHA:0:12} par un commentaire" >&2
    return 0
  fi
  echo "PR $PR refusée : auteur $assoc, dépôt de tête « ${head_repo:-supprimé} ». Rien n'est récupéré ni exécuté."
  echo "Pour l'autoriser après relecture du code : un OWNER ou un MEMBER commente la ligne « CI autorisée $SHA »."
  exit "$CI_EXIT_REFUS"
}

if [ "$NIGHTLY" = 1 ]; then
  BASE=main
  retry git -C "$ROOT" fetch -q origin main || exit "$CI_EXIT_INFRA"
  SHA="$(git -C "$ROOT" rev-parse "origin/main^{commit}")" || exit 2
  [[ "$SHA" =~ ^[0-9a-f]{40}$ ]] || exit 2
else
  pr_gate
fi
if [ "$DRY" = 1 ]; then
  retry git -C "$ROOT" fetch -q origin "pull/$PR/head" "$BASE" || exit "$CI_EXIT_INFRA"
  git -C "$ROOT" cat-file -e "$SHA^{commit}" 2>/dev/null || { echo "la tête ${SHA:0:12} n'est plus publiée (push concurrent ?)"; exit "$CI_EXIT_SHA"; }
  CHANGED="$(git -C "$ROOT" diff --name-only --no-renames "origin/$BASE...$SHA")" || exit 2
  # Le plan se lit sur l'arbre de la PR sans l'extraire : liste des chemins du commit.
  TREE="$(mktemp -d)" || exit 2; trap 'rm -rf "$TREE"' EXIT
  git -C "$ROOT" ls-tree -r --name-only "$SHA" | while IFS= read -r f; do
    case "$f" in catala-rust/*|regles/*) mkdir -p "$TREE/${f%%/*}" ;; esac
    case "$f" in *.catala_fr) mkdir -p "$TREE/$(dirname -- "$f")"; : >"$TREE/$f" ;; esac
  done
  plan "$TREE"
  echo "dry-run pr=$PR sha=${SHA:0:12} base=$BASE fichiers_modifiés=$(printf '%s\n' "$CHANGED" | grep -c .)"
  echo "plan : $PLAN"
  if [ "$WANT_CLERK" = 1 ]; then
    if catala_toolchain_check; then echo "chaîne Catala : $CATALA_TOOLCHAIN_REAL (switch $CATALA_SWITCH)"
    elif [ "$HAS_CATALA_FILES" = 1 ]; then echo "chaîne Catala : ABSENTE ($CATALA_WHY) : la CI échouerait"
    else echo "chaîne Catala : absente ($CATALA_WHY), sans fichier .catala_fr : clerk test signalé « non lancé »"; fi
  fi
  exit 0
fi

WT="$ROOT/.wt/ci-$PR"
LOGDIR="$ROOT/.orch/ci-logs"; mkdir -p "$LOGDIR"
# Une seule exécution par PR à la fois : une seconde supprimerait (rm -rf) le worktree et le répertoire
# target de la première. Erreur d'infrastructure.
mkdir -p "$ROOT/.orch"
if [ "$NIGHTLY" = 0 ]; then exec 6>"$ROOT/.orch/pr$PR.lock"; flock -n 6 || { echo "une autre exécution de internal-ci est active pour la PR $PR"; exit "$CI_EXIT_INFRA"; }; fi
# Deux nocturnes (timer + lancement manuel) partageraient .wt/ci-nightly et target-ci/prnightly. fd 8 est fermé pour le bac à sable.
if [ "$NIGHTLY" = 1 ]; then exec 8>"$ROOT/.orch/nightly.lock"; flock -n 8 || { echo "une autre exécution --nightly est active"; exit 2; }; fi
if [ "$NIGHTLY" = 1 ]; then LOG="$LOGDIR/nightly-$(date -u +%F)-${SHA:0:12}.log"; else LOG="$LOGDIR/pr$PR-${SHA:0:12}.log"; fi
HOST="$(hostname -s)"
# Un répertoire target par PR : des CI concurrentes sur un même target (écriture dans le bac à sable) se corrompent.
TARGET="$ROOT/target-ci/pr$PR"
# Répertoire propre à l'exécution : CARGO_HOME des gates, vendor, copie de la base d'avis. Vidé au début et à la fin.
RUN="$ROOT/.orch/ci-run-$PR"
RUNCH="$RUN/cargo-home"; VENDOR="$RUN/vendor"; ADV_COPY="$RUN/advisory-dbs"
# Cache partagé, écrit par le seul code de confiance : crates adressées par leur sha256 (revérifié à chaque
# usage) et base d'avis. Jamais monté tel quel dans le bac à sable.
CHOME="$ROOT/.orch/ci-cargo-home"
SHIMS="$ROOT/.orch/ci-shims"
purge() { # supprime aussi le vendor, verrouillé en lecture seule après extraction
  local d; for d in "$@"; do [ -e "$d" ] && chmod -R u+w -- "$d" 2>/dev/null; rm -rf --one-file-system -- "$d"; done; return 0
}
purge "$RUN" "$TARGET"   # rien d'une exécution précédente (même tuée) ne survit
mkdir -p "$TARGET" "$CHOME/crates" "$SHIMS" "$RUNCH/advisory-dbs" "$VENDOR"
CARGO_DENY="$(command -v cargo-deny)" || { echo "cargo-deny est requis"; exit 2; }
command -v bwrap >/dev/null || { echo "bwrap est requis"; exit 2; }
RUSTUP_HOME_HOST="${RUSTUP_HOME:-$HOME/.rustup}"
CARGO_BIN_HOST="$HOME/.cargo/bin"
status() { # état description (seule voie d'écriture vers GitHub avec le commentaire ; jamais dans le bac à sable)
  echo "statut : $1 : $2" >&2
  [ "$POST" = 1 ] || return 0
  retry gh api -X POST "repos/$REPO/statuses/$SHA" -f state="$1" -f context="$CTX" \
    -f description="${2:0:140}" >/dev/null
}

# cargo-deny ne doit pas chercher à récupérer quoi que ce soit dans la phase de gates hors ligne : la base
# d'avis est récupérée avant, et la cale force --offline (`just ci` reste inchangé).
cat >"$SHIMS/cargo-deny" <<'SHIM'
#!/bin/sh
# cargo appelle `cargo-deny deny <args>` ; --offline est un drapeau global et précède la sous-commande.
[ "$1" = deny ] && shift
exec /cargo-bin/cargo-deny --offline "$@"
SHIM
# La source vendor est imposée en ligne de commande : `--config` l'emporte sur tout fichier de configuration
# (les variables CARGO_SOURCE_* ne l'emportent pas sur une table [source] d'un .cargo/config.toml).
cat >"$SHIMS/cargo" <<'SHIM'
#!/bin/sh
tc=""; case "$1" in +*) tc="$1"; shift ;; esac
for c in /cargo-bin/cargo /usr/bin/cargo; do
  [ -x "$c" ] && exec "$c" $tc --config 'source.crates-io.replace-with="civendor"' \
    --config 'source.civendor.directory="/vendor"' --config 'net.offline=true' "$@"
done
echo "cale cargo : aucun cargo dans /cargo-bin ni /usr/bin" >&2; exit 127
SHIM
chmod +x "$SHIMS/cargo-deny" "$SHIMS/cargo"

# /usr est monté en lecture seule (pas de surcouche inscriptible) et /sys n'est pas monté du tout :
# libre-paie n'a ni tests noyau ni VM.
# Le bac à sable est créé par `sandbox commande...` ; cwd = worktree de la PR ; jamais de réseau.
sandbox() {
  local -a args=(
    --unshare-all --die-with-parent --new-session --clearenv
    --ro-bind /usr /usr --ro-bind /etc /etc
    --symlink usr/lib /lib --symlink usr/lib64 /lib64 --symlink usr/bin /bin --symlink usr/bin /sbin
    --proc /proc --dev /dev --tmpfs /tmp --tmpfs /home --tmpfs /run
    --ro-bind "$RUSTUP_HOME_HOST" /rustup
    --ro-bind "$CARGO_BIN_HOST" /cargo-bin
    --ro-bind "$SHIMS" /ci-shims
    --bind "$TARGET" /target
    --bind "$WT" /work --chdir /work
    # Le gitfile est en lecture seule : une PR qui le réécrirait en `gitdir: <répertoire d'attaque>`
    # (core.fsmonitor, hooks) ferait exécuter son code hors du bac à sable par toute commande git ultérieure.
    --ro-bind "$WT/.git" /work/.git
    # Liste des fichiers suivis à ce SHA, écrite côté hôte : le gitfile du worktree ne pointe vers rien dans le
    # bac à sable, et les contrôles du dépôt (arrondis, taux) énumèrent les fichiers suivis, jamais le disque.
    --ro-bind "$TRACKED" /ci-fichiers-suivis.lst --setenv CI_FICHIERS_SUIVIS /ci-fichiers-suivis.lst
    --setenv RUSTUP_TOOLCHAIN "$CHANNEL"
    --setenv HOME /home/ci --setenv USER ci --setenv LANG C.UTF-8 --setenv TERM dumb
    --setenv RUSTUP_HOME /rustup --setenv CARGO_HOME /cargo-home --setenv CARGO_TARGET_DIR /target
    --setenv RUSTUP_AUTO_INSTALL 0 --setenv CARGO_INCREMENTAL 0 --setenv CARGO_BUILD_JOBS 6
    --setenv GIT_CONFIG_GLOBAL /dev/null --setenv GIT_CONFIG_NOSYSTEM 1 --setenv GIT_TERMINAL_PROMPT 0
  )
  [ -d /run/systemd/resolve ] && args+=(--ro-bind /run/systemd/resolve /run/systemd/resolve)
  # CARGO_HOME de confiance en lecture seule : config.toml (source de remplacement vers /vendor, hors ligne),
  # rien d'autre. Pas de registry/ : aucun cache partagé n'est visible. Le vendor est en lecture seule.
  # Le `.cargo/` racine de la PR est masqué, et la cale `cargo` impose la source par `--config`, qui l'emporte
  # sur tout fichier de configuration (y compris un `sous-dossier/.cargo/config.toml`). Le code de la PR peut
  # toujours appeler /cargo-bin/cargo directement : ce n'est pas une frontière, le réseau étant coupé (risque 4).
  args+=(--ro-bind "$RUNCH" /cargo-home --ro-bind "$VENDOR" /vendor --tmpfs /work/.cargo
    --setenv CARGO_NET_OFFLINE true --setenv PATH "/ci-shims:/cargo-bin:/usr/bin${SANDBOX_PATH_EXTRA:-}")
  # cargo-deny prend un verrou exclusif dans advisory-dbs/ : il reçoit une copie jetable de la base,
  # recopiée avant chaque gate et supprimée en sortie. Le cache partagé reste intact.
  rm -rf --one-file-system "$ADV_COPY" && mkdir -p "$ADV_COPY" || return 2
  if [ -d "$CHOME/advisory-dbs" ]; then cp -a "$CHOME/advisory-dbs/." "$ADV_COPY/" || return 2; fi
  args+=(--bind "$ADV_COPY" /cargo-home/advisory-dbs)
  # Montages et variables supplémentaires en dernier : bwrap applique les arguments dans l'ordre, et
  # --clearenv aurait supprimé un --setenv antérieur.
  args+=("${SANDBOX_EXTRA[@]}")
  # Aucun descripteur hérité (verrous, harnais, multiplexeur…) n'entre dans le bac à sable : seuls 0, 1, 2.
  ( close_inherited_fds; exec bwrap "${args[@]}" "$@" )
}
close_inherited_fds() {
  local f n
  for f in /proc/"$BASHPID"/fd/*; do
    n="${f##*/}"
    [[ "$n" =~ ^[0-9]+$ ]] && [ "$n" -gt 2 ] && eval "exec $n>&-"
  done
  return 0
}
declare -a SANDBOX_EXTRA=(); SANDBOX_PATH_EXTRA=""

status pending "en cours sur $(hostname -s)"
if [ "$NIGHTLY" = 1 ]; then retry git -C "$ROOT" fetch -q origin main
elif [ "$BASE" = main ]; then retry git -C "$ROOT" fetch -q origin "pull/$PR/head" main
else retry git -C "$ROOT" fetch -q origin "pull/$PR/head" "$BASE" main; fi \
  || { status error "infrastructure : git fetch depuis origin en échec après réessais"; exit "$CI_EXIT_INFRA"; }
# Le commit testé est exactement $SHA, lu une seule fois : jamais la tête du moment.
git -C "$ROOT" cat-file -e "$SHA^{commit}" 2>/dev/null \
  || { status error "la tête ${SHA:0:12} n'est plus publiée (push concurrent ?)"; exit "$CI_EXIT_SHA"; }
cleanup_wt() { # ne jamais laisser de fichiers écrits par la PR (ni de gitfile détournable) dans .wt/
  git -C "$ROOT" worktree remove --force "$WT" 2>/dev/null || rm -rf --one-file-system "$WT"
  git -C "$ROOT" worktree prune
}
cleanup_wt
git -C "$ROOT" worktree add -q --detach "$WT" "$SHA" || { status error "création du worktree en échec"; exit 2; }
TRACKED="$RUN/fichiers-suivis.lst"
git -C "$ROOT" ls-tree -r -z "$SHA" >"$TRACKED" || { status error "liste des fichiers suivis en échec"; exit 2; }
# Les répertoires target par PR sont supprimés après l'exécution ; celui du nocturne est conservé.
cleanup_target() { purge "$TARGET"; }
trap 'cd "$ROOT" && cleanup_wt && cleanup_target; rm -f "${DENY_MAIN:-}"; purge "$RUN"' EXIT

# Respect de la chaîne épinglée (rust-toolchain.toml) : installée HORS du bac à sable (téléchargée et
# vérifiée par rustup, pas compilée depuis du code de PR). Le bac à sable monte rustup en lecture seule.
# Le fichier est contrôlé par la PR et rustup honore les toolchains `path = "/abs/dir"` : lancer rustup/rustc
# avec le worktree pour cwd exécuterait des binaires de PR HORS du bac à sable (avec le jeton gh de l'hôte).
# Le fichier est donc validé strictement (seulement channel/components/targets/profile, une ligne, jeu de
# caractères sûr), chaque appel rustup extérieur nomme la chaîne explicitement et part d'un cwd neutre.
# `toolchain install` n'ajoute pas les composants/cibles à une chaîne déjà installée : on les ajoute ici.
TCF="$WT/rust-toolchain.toml"
if [ ! -f "$TCF" ] || [ -L "$TCF" ] \
  || grep -vE '^[[:space:]]*(#.*)?$|^\[toolchain\][[:space:]]*$|^(channel|components|targets|profile) *= *' "$TCF" | grep -q .; then
  status error "rust-toolchain.toml : absent ou clé non prise en charge"; exit 2
fi
TC_LIST() { sed -n "s/^$1 *= *\[\(.*\)\].*/\1/p" "$TCF" | tr -d '"' | tr ',' ' '; }
CHANNEL="$(sed -n 's/^channel *= *"\([^"]*\)" *$/\1/p' "$TCF")"
[[ "$CHANNEL" =~ ^(stable|beta|nightly|[0-9]+\.[0-9]+(\.[0-9]+)?)(-[0-9]{4}-[0-9]{2}-[0-9]{2})?$ ]] \
  || { status error "rust-toolchain.toml : canal invalide"; exit 2; }
COMPONENTS="$(TC_LIST components)"; TARGETS="$(TC_LIST targets)"
for x in $COMPONENTS $TARGETS; do
  [[ "$x" =~ ^[a-z0-9][a-z0-9_.-]*$ ]] || { status error "rust-toolchain.toml : composant ou cible invalide"; exit 2; }
done
cd / || exit 2
# Sérialisé par flock : des CI concurrentes qui installent la même chaîne ont déjà laissé un composant à moitié installé.
exec 9>"$ROOT/.orch/rustup.lock"; flock 9
if ! { rustup toolchain install "$CHANNEL" --profile minimal \
  && rustup target add --toolchain "$CHANNEL" "$(rustup run "$CHANNEL" rustc -vV | sed -n 's/^host: //p')" \
  && { [ -z "$COMPONENTS" ] || rustup component add --toolchain "$CHANNEL" $COMPONENTS; } \
  && { [ -z "$TARGETS" ] || rustup target add --toolchain "$CHANNEL" $TARGETS; }; } >&2; then
  status error "installation de la chaîne Rust en échec"; exit 2
fi
exec 9>&-   # déverrouille et ne fuit pas le descripteur dans le bac à sable
cd "$ROOT" || exit 2
# Sources Cargo : défense en profondeur avant le fetch (lib/cargo_sources.py check, tomllib, hors du bac à
# sable, fichiers de la PR lus comme données). La garantie vient du fetch lui-même, qui n'interprète aucun
# manifeste : ni `path`, ni `workspace.members`, ni lien symbolique de la PR n'atteint le réseau.
CARGO_SOURCES_PY="$SCRIPT_DIR/lib/cargo_sources.py"
cargo_sources_check() {
  SRC_WHY="$(cd / && python3 -I -B "$CARGO_SOURCES_PY" check "$1" 2>&1 >/dev/null)" && return 0
  SRC_WHY="${SRC_WHY:-analyse des sources Cargo en échec}"; return 1
}
if ! cargo_sources_check "$WT"; then
  echo "sources Cargo refusées : $SRC_WHY" >&2
  status error "sources Cargo refusées : seul crates.io est admis"; exit 2
fi
# cargo deny fetch utilise le deny.toml de MAIN (db-urls, sources), jamais celui de la PR.
DENY_MAIN="$ROOT/.orch/ci-deny-main-$PR.toml"
if [ "$(git -C "$ROOT" ls-tree origin/main deny.toml | cut -d' ' -f1)" = 100644 ]; then
  git -C "$ROOT" show origin/main:deny.toml >"$DENY_MAIN" || { status error "lecture du deny.toml de main en échec"; exit 2; }
else
  printf '[advisories]\n' >"$DENY_MAIN"   # main sans deny.toml : base d'avis par défaut (RustSec)
fi
# CARGO_HOME des gates, écrit par ce script : seule source = le vendor vérifié, hors ligne.
cat >"$RUNCH/config.toml" <<'CFG'
[source.crates-io]
replace-with = "civendor"

[source.civendor]
directory = "/vendor"

[net]
offline = true
CFG
# Manifeste synthétique (aucun contenu de la PR) : cargo-deny en exige un pour récupérer la base d'avis.
DENY_WORK="$RUN/base-avis"; mkdir -p "$DENY_WORK/src"; : >"$DENY_WORK/src/lib.rs"
printf '[package]\nname = "ci-base-avis"\nversion = "0.0.0"\nedition = "2021"\npublish = false\n' >"$DENY_WORK/Cargo.toml"
trusted_fetch() { # hors du bac à sable : code de confiance, URL fixes, aucune donnée de la PR sauf Cargo.lock
  (cd / && python3 -I -B "$CARGO_SOURCES_PY" fetch "$WT" "$CHOME/crates" "$VENDOR" "$DENY_MAIN") || return 1
  (cd "$DENY_WORK" && env -i PATH=/usr/bin:/bin HOME="$DENY_WORK" CARGO_HOME="$CHOME" \
    "$CARGO_DENY" --config "$DENY_MAIN" fetch db)
}

plan "$WT"
echo "plan : $PLAN" >&2

declare -a RESULTS=(); FAIL=0
step() { # nom, commande...
  local name="$1"; shift
  local t0=$SECONDS
  echo "=== $name : $*" >>"$LOG"
  # Par un tube, pas par le descripteur du journal : le bac à sable ne doit pas pouvoir tronquer le journal.
  if "$@" 2>&1 </dev/null | cat >>"$LOG"; then RESULTS+=("| \`$name\` | ✅ réussi | $((SECONDS-t0)) s |")
  else RESULTS+=("| \`$name\` | ❌ ÉCHEC | $((SECONDS-t0)) s |"); FAIL=1; fi
}

FETCH_RC=0
: >"$LOG"
echo "runner=$HOST sha=$SHA pr=$PR" >>"$LOG"
ci_fetch_step "fetch (crates.io par URL fixe et sha256, base d'avis ; hors bac à sable, aucun manifeste de la PR)" \
  trusted_fetch || FETCH_RC=$?
# Réessais épuisés sur une erreur réseau : le verdict est inconnu, ce n'est pas un échec du code. `error`
# (et non `failure`) + un code de sortie distinct permettent à la file de fusion de réessayer une fois.
if [ "$FETCH_RC" = "$CI_EXIT_INFRA" ]; then
  status error "infrastructure : échec réseau du fetch après réessais (pas un échec du code) ; hôte=$HOST"
  echo "internal-ci $PR ${SHA:0:12} : erreur d'infrastructure (journal : $LOG)" >&2
  exit "$CI_EXIT_INFRA"
fi
FETCH_FAIL=$FAIL
# Chaîne Catala pour `just ci` aussi : la recette `arrondis` (scripts/controle_arrondis.py) appelle
# `catala dcalc` et lit CATALA_TOOLCHAIN / CATALA_SWITCH, comme le contrat de `clerk test`. Sans chaîne valide,
# rien n'est monté et la recette ÉCHOUE (jamais un passage silencieux).
catala_sandbox_env() {
  SANDBOX_EXTRA=(--ro-bind "$CATALA_TOOLCHAIN_REAL" "$CATALA_TOOLCHAIN_REAL"
    --setenv CATALA_TOOLCHAIN "$CATALA_TOOLCHAIN_REAL" --setenv CATALA_SWITCH "$CATALA_SWITCH"
    --setenv OPAMROOT "$CATALA_TOOLCHAIN_REAL" --setenv OPAMSWITCH "$CATALA_SWITCH"
    --setenv OPAMNOSELFUPGRADE 1 --setenv OPAMCOLOR never --setenv OPAMYES 1)
  SANDBOX_PATH_EXTRA=":$CATALA_TOOLCHAIN_REAL/$CATALA_SWITCH/bin"
}
if [ "$FAIL" = 0 ]; then
  if catala_toolchain_check; then catala_sandbox_env; fi
  step "just ci" sandbox just ci
  SANDBOX_EXTRA=(); SANDBOX_PATH_EXTRA=""
fi
# clerk test : lancé même si `just ci` a échoué, pour que le verdict montre les deux ; jamais sauté si la PR a des règles.
if [ "$FETCH_FAIL" = 0 ] && [ "$WANT_CLERK" = 1 ]; then
  if catala_toolchain_check; then
    catala_sandbox_env
    step "clerk test" sandbox clerk test
    SANDBOX_EXTRA=(); SANDBOX_PATH_EXTRA=""
  elif [ "$HAS_CATALA_FILES" = 1 ]; then
    RESULTS+=("| \`clerk test\` | ❌ ÉCHEC : fichiers .catala_fr présents, chaîne Catala absente ($CATALA_WHY) | |"); FAIL=1
    echo "clerk test : ÉCHEC, chaîne Catala absente ($CATALA_WHY)" >>"$LOG"
  else
    RESULTS+=("| \`clerk test\` | ⚠️ non lancé : aucun fichier .catala_fr ($CATALA_WHY) | |")
  fi
fi
if [ "$NIGHTLY" = 1 ] && [ "$FETCH_FAIL" = 0 ]; then
  # Gate indépendante : l'échec d'une gate ne doit pas masquer les autres.
  step "cargo deny check advisories" sandbox cargo deny check advisories
fi

LOGSHA="$(sha256sum "$LOG" | cut -d' ' -f1)"
if [ "$FAIL" = 0 ]; then STATE=success; else STATE=failure; fi
# Limite de 140 caractères : le SHA-256 complet du journal et l'hôte passent en premier (jamais tronqués),
# puis la couverture en forme courte.
status "$STATE" "sha256=$LOGSHA hôte=${HOST:0:20} ; $PLAN_SHORT"

# Texte venant de la PR, publié sous le compte du mainteneur : retire les backticks (pour qu'il ne ferme pas la
# clôture de code), les caractères de contrôle et de format Unicode (ANSI, bidi, largeur nulle), et l'UTF-8
# invalide. Sans perl : seul l'ASCII imprimable reste.
sanitize() {
  if command -v perl >/dev/null && command -v iconv >/dev/null; then
    iconv -f UTF-8 -t UTF-8 -c 2>/dev/null | perl -CSD -pe 's/[^\P{C}\n]//g; tr/`//d'
  else LC_ALL=C tr -cd '[:print:]\n' | tr -d '`'; fi
}
excerpt() {
  grep -aE 'FAILED|panicked|^error|GATE|failed|^FAIL|RUSTSEC|Vulnerab|ÉCHEC' "$LOG" | head -40 | cut -c1-300 | sanitize
}
if [ "$POST" = 1 ] && [ "$NIGHTLY" = 1 ]; then
  if [ "$FAIL" = 1 ]; then
    # Limite de débit : une seule issue ouverte à la fois ; les échecs suivants la commentent.
    DATE="$(date -u +%F)"; TPFX="Échec de la CI interne nocturne"; TITLE="$TPFX $DATE"
    BODY="$(
      echo "La CI interne nocturne (\`internal-ci/nightly\`) a échoué le $DATE sur \`main\` @ \`${SHA:0:12}\` (hôte \`$HOST\`)."
      echo; echo "Journal : \`$(basename "$LOG")\` sur l'hôte, SHA-256 \`$LOGSHA\`."
      echo; echo "| Gate | Résultat | Durée |"; echo "|---|---|---|"; printf '%s\n' "${RESULTS[@]}"
      echo; echo "<details><summary>Extrait de l'échec</summary>"; echo; echo '```'; excerpt; echo '```'; echo "</details>"
    )"
    NUM="$(retry gh issue list -R "$REPO" --state open --search "\"$TPFX\" in:title" --json number,title \
      --jq "[.[]|select(.title|startswith(\"$TPFX \"))]|sort_by(.number)[0].number // empty")"
    printf '%s\n' "$BODY" >"$LOGDIR/.issue-body.md"
    if [ -n "$NUM" ]; then retry gh issue comment "$NUM" -R "$REPO" --body-file "$LOGDIR/.issue-body.md" >/dev/null
    else retry gh issue create -R "$REPO" --title "$TITLE" --label "type:bug,priorite:haute,zone:outillage" --body-file "$LOGDIR/.issue-body.md" >/dev/null; fi
    rm -f "$LOGDIR/.issue-body.md"
  fi
elif [ "$POST" = 1 ]; then
  {
    echo "### internal-ci : **$STATE** pour \`${SHA:0:12}\`"
    echo
    echo "Hôte : \`$HOST\` (interne, bac à sable bwrap, gates sans réseau)."
    echo; echo "Fetch : crates.io par URL fixe, sha256 vérifiés contre \`Cargo.lock\`, hors bac à sable ; aucun manifeste de la PR interprété avec le réseau."
    echo; echo "Couverture : **$PLAN**."
    echo; echo "Journal : \`$(basename "$LOG")\` sur l'hôte, SHA-256 \`$LOGSHA\`."
    echo
    echo "| Gate | Résultat | Durée |"; echo "|---|---|---|"
    printf '%s\n' "${RESULTS[@]}"
    if [ "$FAIL" = 1 ]; then
      echo; echo "<details><summary>Extrait de l'échec</summary>"; echo; echo '```'
      # Texte venant de la PR : retire les backticks pour qu'il ne ferme pas la clôture de code.
      excerpt
      echo '```'; echo "</details>"
    fi
  } > "$LOGDIR/.comment-$PR.md"
  retry gh pr comment "$PR" -R "$REPO" --body-file "$LOGDIR/.comment-$PR.md" >/dev/null; rm -f "$LOGDIR/.comment-$PR.md"
fi

echo "internal-ci $PR ${SHA:0:12} : $STATE (journal : $LOG, sha256 $LOGSHA)"
[ "$STATE" = success ]
