#!/usr/bin/env bash
# File de fusion séquentielle : pour chaque PR approuvée sur sa tête exacte et à jour avec main, lance la CI
# interne sur ce SHA et fusionne en squash si elle est verte. Usage : scripts/merge-queue.sh <pr>...
#
# * UNE SEULE file à la fois : un flock global (la protection « à jour avec main » fait qu'une fusion
#   d'une seconde file invaliderait la CI verte de la PR testée par la première). Une seconde invocation
#   sort avec le code 4 et un message clair. Verrou : $MERGE_QUEUE_LOCK, par défaut
#   ${XDG_RUNTIME_DIR:-/tmp}/libre-paie-merge-queue.lock (libéré à la sortie du processus).
# * Barrière de revue : le DERNIER commentaire ou la DERNIÈRE revue commençant par « Revue indépendante »,
#   écrit par un auteur OWNER, MEMBER ou COLLABORATOR (le dépôt est PUBLIC), fait foi. Son verdict est sa
#   DERNIÈRE LIGNE NON VIDE, qui doit valoir exactement « APPROUVÉ » (seuls les blancs en bord de ligne sont
#   ignorés) ; toute autre forme est un refus. Il doit porter exactement une ligne « SHA : <sha40> ».
#   La description de la PR ne compte jamais. Tous les agents partagent un compte GitHub : le verdict est un
#   commentaire, pas une approbation formelle.
# * Un seul SHA : la file lit la tête UNE fois. Le SHA approuvé, le SHA testé (passé à internal-ci.sh par
#   --sha, qui teste exactement ce commit et publie le statut dessus) et celui de --match-head-commit doivent
#   être identiques ; toute divergence interdit la fusion. Si la branche n'est pas à jour, la file demande un
#   update-branch puis s'arrête : la tête a changé, l'approbation ne vaut plus, une nouvelle revue est due.
# * La CI interne est celle de MAIN : la file se place sur main et le met à jour avant de la lancer, donc
#   une PR ne peut pas modifier le script qui la juge. Seule une PR qui vise main est acceptée.
# * Chaque appel réseau est réessayé. Une sortie d'infrastructure (3) de internal-ci est réessayée une fois.
# Sortie : 0 tout fusionné, 1 au moins une PR non fusionnée, 4 une autre file tourne.
# Variables pour les tests uniquement : MQ_REPO, MQ_REPO_ROOT, MQ_CI, MQ_RETRY_SLEEP.
set -u
R=${MQ_REPO:-nudibranches-tech/libre-paie}
ROOT=${MQ_REPO_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}
CI=${MQ_CI:-scripts/internal-ci.sh}
SLEEP_UNIT=${MQ_RETRY_SLEEP:-10}
LOCK=${MERGE_QUEUE_LOCK:-${XDG_RUNTIME_DIR:-/tmp}/libre-paie-merge-queue.lock}

exec 9>"$LOCK" || { echo "merge-queue : impossible d'ouvrir le verrou $LOCK" >&2; exit 4; }
if ! flock -n 9; then
  echo "merge-queue : une autre file de fusion tourne déjà (verrou $LOCK) ; une seule file à la fois. Rien n'est lancé." >&2
  exit 4
fi

# Instantané de la PR : « tête|base|verdict|sha approuvé ». verdict : APPROUVÉ, CHANGEMENTS DEMANDÉS, invalide
# ou none ; sha : le SHA de l'unique ligne « SHA : <sha40> », sinon absent. Correspondance exacte, sensible à
# la casse : une forme Unicode décomposée, du gras ou un caractère de largeur nulle donnent « invalide ».
SNAP_JQ='([(.comments[] | {t: .createdAt, b: .body, a: .authorAssociation}), (.reviews[] | {t: .submittedAt, b: .body, a: .authorAssociation})]
  | map(select(.a == "OWNER" or .a == "MEMBER" or .a == "COLLABORATOR"))
  | map(select(.b | test("^\\s*(\\*\\*)?Revue ind[ée]pendante"; "i"))) | sort_by(.t) | last
  | if . == null then "none|absent" else
      (.b | split("\n") | map(gsub("^[ \t\r]+|[ \t\r]+$"; ""))) as $l
      | ([$l[] | select(. != "")] | last // "") as $v
      | ([$l[] | select(test("^SHA : [0-9a-f]{40}$"))]) as $s
      | (if $v == "APPROUVÉ" or $v == "CHANGEMENTS DEMANDÉS" then $v else "invalide" end)
        + "|" + (if ($s | length) == 1 then $s[0][6:] else "absent" end)
    end) as $r
  | "\(.headRefOid)|\(.baseRefName)|\($r)"'
retry() { local n; for n in 1 2 3 4 5 6; do "$@" && return 0; sleep $((n * SLEEP_UNIT)); done; return 1; }
snapshot() { retry gh pr view "$1" -R "$R" --json headRefOid,baseRefName,comments,reviews --jq "$SNAP_JQ"; }
fails=0
for pr in "$@"; do
  [[ "$pr" =~ ^[0-9]+$ ]] || { echo "PR « $pr » : numéro invalide"; fails=1; continue; }
  cd "$ROOT" && git checkout -q main && retry git pull -q || { echo "PR $pr : impossible de tirer main (réseau)"; fails=1; continue; }
  snap=$(snapshot "$pr") || { echo "PR $pr : impossible de lire la PR (réseau)"; fails=1; continue; }
  IFS='|' read -r head base verdict approved <<<"$snap"
  [[ "$head" =~ ^[0-9a-f]{40}$ ]] || { echo "PR $pr : tête invalide, non fusionnée"; fails=1; continue; }
  [ "$base" = main ] || { echo "PR $pr : la base n'est pas main, non fusionnée"; fails=1; continue; }
  if [ "$verdict" != "APPROUVÉ" ]; then
    echo "PR $pr : pas encore de revue approuvante (dernière revue indépendante : $verdict), non fusionnée"; fails=1; continue; fi
  if [ "$approved" != "$head" ]; then
    echo "PR $pr : la revue approuve ${approved:0:12}, la tête est ${head:0:12} ; nouvelle revue nécessaire, non fusionnée"; fails=1; continue; fi
  retry git fetch -q origin
  if ! git merge-base --is-ancestor origin/main "$head" 2>/dev/null; then
    # La mise à jour crée une nouvelle tête que personne n'a relue : on s'arrête là.
    if retry gh pr update-branch "$pr" -R "$R" >/dev/null 2>&1; then
      echo "PR $pr PAS À JOUR avec main : branche mise à jour, la tête a changé ; nouvelle revue sur le nouveau SHA nécessaire, non fusionnée"
    else echo "PR $pr PAS À JOUR avec main et mise à jour impossible (conflits ?), non fusionnée"; fi
    fails=1; continue
  fi
  for attempt in 1 2; do
    # 9>&- : la CI ne doit pas hériter du verrou, sinon un processus qu'elle laisse traîner le tiendrait à jamais.
    "$CI" "$pr" --sha "$head" >/dev/null 2>&1 9>&-; rc=$?
    [ $rc = 3 ] && [ $attempt = 1 ] && { echo "PR $pr : erreur d'infrastructure, nouvel essai unique"; continue; }
    break
  done
  if [ $rc != 0 ]; then echo "PR $pr CI EN ÉCHEC (rc=$rc)"; fails=1; continue; fi
  # Dernier contrôle : la revue et la tête n'ont pas bougé pendant la CI.
  snap2=$(snapshot "$pr") || { echo "PR $pr : impossible de relire la PR (réseau), non fusionnée"; fails=1; continue; }
  if [ "$snap2" != "$snap" ]; then
    echo "PR $pr : la tête ou la revue a changé pendant la CI, non fusionnée"; fails=1; continue; fi
  if retry gh pr merge "$pr" -R "$R" --squash --match-head-commit "$head" >/dev/null 2>&1; then
    echo "PR $pr FUSIONNÉE (${head:0:12})"
    retry git pull -q 2>/dev/null
  else echo "PR $pr fusion refusée (tête modifiée ? statut non publié ?)"; fails=1; fi
done
exit $fails
