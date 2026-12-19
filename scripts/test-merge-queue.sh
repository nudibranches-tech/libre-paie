#!/usr/bin/env bash
# Banc de test de scripts/merge-queue.sh : dépôt jetable, origin factice, gh et CI factices.
# Rien ne touche le vrai dépôt, GitHub ou le réseau. Usage : scripts/test-merge-queue.sh
# Couvre : verdict = dernière ligne non vide (corps piégés), ligne « SHA : », SHA unique approuvé = testé =
# fusionné, update-branch suivi d'un arrêt, base main, tête validée, verrou, réessai, fusion.
set -uo pipefail
SRC="$(cd "$(dirname "$0")" && pwd)"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
fail=0; ok() { echo "ok: $1"; }; bad() { echo "FAIL: $1"; fail=1; }
command -v jq >/dev/null || { echo "jq est requis"; exit 2; }
bash -n "$SRC/merge-queue.sh" && ok "bash -n" || bad "bash -n"

git init -q --bare "$T/origin.git"
git init -q -b main "$T/repo"; cd "$T/repo" || exit 2
git config user.email t@t; git config user.name t
echo a >f; git add -A; git commit -qm init; git remote add origin "$T/origin.git"; git push -q -u origin main
SHA="$(git rev-parse HEAD)"
OTHER="$(printf '%s' "$SHA" | tr 0-9a-f 1-9a-f0)"
export SHA OTHER

# Corps de revue : $GH_BODY (texte, auteur OWNER) ou $GH_JSON (tableau de commentaires complet).
# $GH_BODY2 : corps renvoyé à partir du second instantané (changement pendant la CI).
mkdir -p "$T/bin"
cat >"$T/bin/gh" <<FAKE
#!/bin/sh
echo "gh \$*" >>"$T/gh.log"
case "\$*" in
  *comments,reviews*)
    while [ "\$1" != --jq ]; do shift; done
    echo x >>"$T/snap.count"
    body="\$GH_BODY"; [ -n "\${GH_BODY2:-}" ] && [ "\$(wc -l <"$T/snap.count")" -ge 2 ] && body="\$GH_BODY2"
    c=\${GH_JSON:-\$(jq -cn --arg b "\$body" '[{"createdAt":"2026-01-01T00:00:00Z","authorAssociation":"OWNER","body":\$b}]')}
    jq -n --argjson c "\$c" --argjson r "\${GH_REVIEWS:-[]}" --arg h "\${GH_HEAD:-$SHA}" --arg b "\${GH_BASE:-main}" \
      '{headRefOid:\$h, baseRefName:\$b, comments:\$c, reviews:\$r}' | jq -r "\$2";;
  *"pr merge"*) [ "\${GH_MERGE:-ok}" = ok ] || exit 1;;
  *"pr update-branch"*) [ "\${GH_UPDATE:-ok}" = ok ] || exit 1;;
esac
exit 0
FAKE
# CI factice : codes de sortie pris un par appel dans $T/ci.rcs (0 par défaut)
cat >"$T/ci.sh" <<FAKE
#!/bin/sh
echo "ci \$*" >>"$T/ci.log"; echo "\$(pwd) \$(git rev-parse --abbrev-ref HEAD)" >>"$T/ci.where"
[ -e /proc/\$\$/fd/9 ] && echo LOCKFD >>"$T/ci.lockfd"
rc=\$(head -1 "$T/ci.rcs" 2>/dev/null); [ -n "\$rc" ] && sed -i 1d "$T/ci.rcs"
exit \${rc:-0}
FAKE
chmod +x "$T/bin/gh" "$T/ci.sh"
export PATH="$T/bin:$PATH" MQ_REPO_ROOT="$T/repo" MQ_CI="$T/ci.sh" MQ_RETRY_SLEEP=0 MERGE_QUEUE_LOCK="$T/lock"
OKB="Revue indépendante (Opus) : PR fictive.
Avant le correctif, c'était CHANGEMENTS DEMANDÉS.

SHA : $SHA

APPROUVÉ
"
export GH_BODY="$OKB"
Q() { : >"$T/gh.log"; : >"$T/ci.log"; : >"$T/snap.count"; "$SRC/merge-queue.sh" "$@" 2>&1; }
nomerge() { ! grep -q "pr merge" "$T/gh.log"; }
noci() { [ ! -s "$T/ci.log" ]; }

# --- contrôle positif : un seul SHA de bout en bout ------------------------------------------------------
out=$(Q 7)
[[ $out == *"PR 7 FUSIONNÉE"* ]] && ok "PR approuvée sur sa tête, CI verte : fusionnée" || bad "merge: $out"
grep -q -- "ci 7 --sha $SHA\$" "$T/ci.log" && ok "la CI reçoit le SHA approuvé (--sha)" || bad "ci args: $(cat "$T/ci.log")"
grep -q -- "pr merge 7 .*--squash --match-head-commit $SHA" "$T/gh.log" && ok "fusion squash --match-head-commit sur ce même SHA" || bad "merge flags"
[ "$(grep -c -- "--json headRefOid" "$T/gh.log")" = 2 ] && ok "un instantané avant la CI, un contrôle avant la fusion" || bad "instantanés : $(grep -c headRefOid "$T/gh.log")"
[[ $(head -1 "$T/ci.where") == "$T/repo main" ]] && ok "la CI tourne depuis le dépôt, sur main" || bad "CI hors main: $(head -1 "$T/ci.where")"
[ ! -e "$T/ci.lockfd" ] && ok "la CI n'hérite pas du verrou" || bad "la CI a hérité du verrou"
GH_BODY="${OKB}"$'\r\n\n   \n' Q 7 | grep -q FUSIONNÉE && ok "contrôle positif : lignes vides et CRLF après le verdict ignorées" || bad "lignes vides finales"
out=$(GH_BODY="Revue indépendante
SHA : $SHA
CHANGEMENTS DEMANDÉS" Q 7); [[ $out == *"dernière revue indépendante : CHANGEMENTS DEMANDÉS"* ]] && noci && ok "CHANGEMENTS DEMANDÉS reconnu comme verdict de refus" || bad "changements"

# --- B3 : corps piégés : tout ce qui n'est pas exactement « APPROUVÉ » en dernière ligne est un refus ----
declare -A PIEGES=(
  [mot_cle_plus_haut]="Revue indépendante
APPROUVÉ
SHA : $SHA
Finalement : CHANGEMENTS DEMANDÉS"
  [approuve_cite_puis_refus]="Revue indépendante
Condition pour APPROUVÉ : lier le SHA.
SHA : $SHA
CHANGEMENTS DEMANDÉS"
  [verdict_en_gras]="Revue indépendante
SHA : $SHA
**APPROUVÉ**"
  [verdict_avec_point]="Revue indépendante
SHA : $SHA
APPROUVÉ."
  [verdict_prefixe]="Revue indépendante
SHA : $SHA
Verdict : APPROUVÉ"
  [non_approuve]="Revue indépendante
SHA : $SHA
NON APPROUVÉ"
  [ancien_vocabulaire]="Revue indépendante
SHA : $SHA
MODIFICATIONS DEMANDÉES"
  [minuscules]="Revue indépendante
SHA : $SHA
approuvé"
  [sans_accent]="Revue indépendante
SHA : $SHA
APPROUVE"
  [e_decompose]="Revue indépendante
SHA : $SHA
APPROUVE"$'\u0301'
  [largeur_nulle]="Revue indépendante
SHA : $SHA
APPR"$'\u200b'"OUVÉ"
  [bidi]="Revue indépendante
SHA : $SHA
"$'\u202e'"APPROUVÉ"
  [clos_par_bloc_de_code]="Revue indépendante
SHA : $SHA
\`\`\`
APPROUVÉ
\`\`\`"
  [verdict_puis_post_scriptum]="Revue indépendante
SHA : $SHA
APPROUVÉ
PS : relire le justfile"
  [corps_vide]="Revue indépendante"
)
for k in "${!PIEGES[@]}"; do
  out=$(GH_BODY="${PIEGES[$k]}" Q 8)
  [[ $out == *"pas encore de revue approuvante"* ]] && noci && nomerge && ok "corps piégé « $k » : refus (ni CI, ni fusion)" || bad "piège $k: $out"
done

# --- B2 : ligne « SHA : » ------------------------------------------------------------------------------
for k in absente autre_sha deux_lignes sha_court majuscules espaces_differents; do
  case $k in
    absente) b="Revue indépendante
APPROUVÉ";;
    autre_sha) b="Revue indépendante
SHA : $OTHER
APPROUVÉ";;
    deux_lignes) b="Revue indépendante
SHA : $SHA
SHA : $SHA
APPROUVÉ";;
    sha_court) b="Revue indépendante
SHA : ${SHA:0:12}
APPROUVÉ";;
    majuscules) b="Revue indépendante
SHA : ${SHA^^}
APPROUVÉ";;
    espaces_differents) b="Revue indépendante
SHA: $SHA
APPROUVÉ";;
  esac
  out=$(GH_BODY="$b" Q 8)
  [[ $out == *"nouvelle revue nécessaire"* ]] && noci && nomerge && ok "ligne SHA « $k » : refus (ni CI, ni fusion)" || bad "sha $k: $out"
done
# un push après l'approbation : la tête n'est plus le SHA approuvé
out=$(GH_HEAD="$OTHER" Q 8)
[[ $out == *"nouvelle revue nécessaire"* ]] && noci && nomerge && ok "push après approbation : refus (ni CI, ni fusion)" || bad "push après: $out"
# changement de tête ou de revue pendant la CI : contrôle avant fusion
out=$(GH_BODY2="${OKB/APPROUVÉ/CHANGEMENTS DEMANDÉS}" Q 8)
[[ $out == *"a changé pendant la CI"* ]] && nomerge && ok "revue changée pendant la CI : pas de fusion" || bad "revue pendant CI: $out"
# CI qui refuse un SHA divergent (6) ou une PR non autorisée (5) : pas de fusion
for rc in 5 6; do
  echo $rc >"$T/ci.rcs"; out=$(Q 8)
  [[ $out == *"CI EN ÉCHEC (rc=$rc)"* ]] && nomerge && ok "sortie $rc de la CI : pas de fusion" || bad "ci rc $rc: $out"
done

# --- barrière d'auteur, dernière revue, description ----------------------------------------------------
TRUSTREV="Revue indépendante (seconde passe)
SHA : $SHA
CHANGEMENTS DEMANDÉS"
out=$(GH_REVIEWS="$(jq -cn --arg b "$TRUSTREV" '[{"submittedAt":"2026-01-03T00:00:00Z","authorAssociation":"COLLABORATOR","body":$b}]')" Q 8)
[[ $out == *"CHANGEMENTS DEMANDÉS"* ]] && noci && nomerge && ok "une revue plus récente l'emporte sur l'approbation" || bad "stale: $out"
out=$(GH_JSON="$(jq -cn --arg b "$OKB" '[{"createdAt":"2026-01-01T00:00:00Z","authorAssociation":"NONE","body":$b}]')" Q 8)
[[ $out == *"none"* ]] && noci && nomerge && ok "approbation d'un tiers (NONE) ignorée" || bad "outsider: $out"
out=$(GH_JSON="$(jq -cn --arg b "${OKB/Revue indépendante/auto-relecture}" '[{"createdAt":"2026-01-01T00:00:00Z","authorAssociation":"OWNER","body":$b}]')" Q 8)
[[ $out == *"none"* ]] && noci && ok "un commentaire qui n'est pas une revue indépendante ne compte pas" || bad "none: $out"
grep -q -- "--json headRefOid,baseRefName,comments,reviews --jq" "$T/gh.log" && ! grep -Eq -- "--json [a-zA-Z,]*body" "$T/gh.log" && ok "la barrière ne lit que commentaires et revues" || bad "gate fields"

# --- L2 : base main, tête valide ------------------------------------------------------------------------
out=$(GH_BASE=dev Q 8)
[[ $out == *"base n'est pas main"* ]] && noci && nomerge && ok "base autre que main : refus" || bad "base: $out"
for h in "${SHA:0:12}" "--x" "${SHA^^}"; do
  out=$(GH_HEAD="$h" Q 8)
  [[ $out == *"tête invalide"* ]] && noci && nomerge && ok "tête « ${h:0:14} » invalide : refus" || bad "tête $h: $out"
done

# --- CI ------------------------------------------------------------------------------------------------
echo 1 >"$T/ci.rcs"; out=$(Q 9)
[[ $out == *"CI EN ÉCHEC (rc=1)"* ]] && nomerge && ok "une CI en échec n'est pas fusionnée" || bad "ci fail: $out"
printf '3\n0\n' >"$T/ci.rcs"; out=$(Q 10)
[[ $out == *"nouvel essai unique"* && $out == *"PR 10 FUSIONNÉE"* && $(wc -l <"$T/ci.log") = 2 ]] && ok "sortie infra 3 réessayée une fois, sur le même SHA" || bad "retry: $out"
[ "$(sort -u "$T/ci.log" | wc -l)" = 1 ] && ok "le réessai teste le même SHA" || bad "réessai sur un autre SHA"
printf '3\n3\n' >"$T/ci.rcs"; out=$(Q 11)
[[ $out == *"CI EN ÉCHEC (rc=3)"* && $(wc -l <"$T/ci.log") = 2 ]] && ok "la seconde sortie infra est définitive" || bad "retry limit: $out"
out=$(GH_MERGE=refuse Q 12)
[[ $out == *"fusion refusée"* ]] && ok "fusion refusée signalée" || bad "refused: $out"

# --- update-branch : la tête change, l'approbation ne vaut plus ----------------------------------------
git clone -q "$T/origin.git" "$T/other"; ( cd "$T/other" && git -c user.email=t@t -c user.name=t commit -q --allow-empty -m next && git push -q origin main )
out=$(Q 13)
[[ $out == *"nouvelle revue sur le nouveau SHA nécessaire"* ]] && grep -q "pr update-branch 13" "$T/gh.log" && noci && nomerge \
  && ok "tête périmée : update-branch, puis arrêt (ni CI, ni fusion)" || bad "stale: $out"
out=$(GH_UPDATE=ko Q 13)
[[ $out == *"mise à jour impossible"* ]] && noci && nomerge && ok "update-branch impossible : refus" || bad "update ko: $out"

# plusieurs PR traitées dans l'ordre ; sortie 1 si l'une n'est pas fusionnée
out=$(Q 14 x 15); rc=$?
[[ $out == *"« x » : numéro invalide"* && $out == *"PR 14"* && $out == *"PR 15"* && $rc = 1 ]] && ok "séquence : argument invalide signalé, les autres traitées" || bad "sequential: $out"

# le verrou global : une seconde file sort avec 4 et ne fait rien
( flock 9; out=$("$SRC/merge-queue.sh" 99 2>&1); rc=$?
  [[ $rc = 4 && $out == *"une autre file de fusion tourne déjà"* ]] && ! grep -q "99" "$T/gh.log" && echo LOCK_OK ) 9>"$T/lock" >"$T/lock.out"
grep -q LOCK_OK "$T/lock.out" && ok "seconde file refusée tant que le verrou est tenu" || bad "lock"
out=$(Q 16); [[ $out == *"PR 16"* ]] && ok "le verrou est libéré avec le processus" || bad "lock not released: $out"
exit $fail
