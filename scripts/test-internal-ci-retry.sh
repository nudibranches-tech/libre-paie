#!/usr/bin/env bash
# Banc de test de scripts/internal-ci.sh : exécute une COPIE du script dans un dépôt jetable avec gh, bwrap
# et rustup factices et un origin factice. Rien ne touche le vrai dépôt, GitHub ou le réseau.
# Couvre : barrière d'exécution (auteur, fork, autorisation par SHA), --sha, validation de la tête et de la
# base, sources Cargo, deny.toml de main, CARGO_HOME en lecture seule pendant les gates, descripteurs
# hérités, extrait assaini, réessais réseau, statuts, verrou par PR, chaîne Catala (liste blanche), --dry-run.
# Chaque refus a son contrôle positif. Usage : scripts/test-internal-ci-retry.sh
set -uo pipefail
SRC="$(cd "$(dirname "$0")" && pwd)"
T="$(mktemp -d)"; trap 'chmod -R u+w "$T" 2>/dev/null; rm -rf "$T"' EXIT
fail=0; ok() { echo "ok: $1"; }; bad() { echo "FAIL: $1"; fail=1; }
command -v jq >/dev/null || { echo "jq est requis"; exit 2; }
R=nudibranches-tech/libre-paie

# origin factice avec main et pull/1/head
git init -q --bare "$T/origin.git"
git init -q -b main "$T/repo"; cd "$T/repo" || exit 2
git config user.email t@t; git config user.name t
mkdir -p scripts/lib; cp "$SRC/internal-ci.sh" scripts/; cp "$SRC/lib/ci-retry.sh" "$SRC/lib/cargo_sources.py" scripts/lib/
printf '[toolchain]\nchannel = "stable"\n' >rust-toolchain.toml
printf '[advisories]\n# deny-de-main\n' >deny.toml
git add -A; git commit -qm init; git remote add origin "$T/origin.git"; git push -q origin main
git push -q origin HEAD:refs/pull/1/head; SHA="$(git rev-parse HEAD)"
# Miroir file:// de crates : archives synthétiques, sommes réelles (CI_CRATES_URL, réservé aux tests).
MIRROR="$T/miroir"
mkcrate() { # nom version [commande-dans-le-répertoire...] -> affiche le sha256 de l'archive
  local n="$1" v="$2" w f; shift 2; w="$(mktemp -d "$T/crate.XXXX")"; mkdir -p "$w/$n-$v/src" "$MIRROR/$n"
  printf '[package]\nname = "%s"\nversion = "%s"\nedition = "2021"\n' "$n" "$v" >"$w/$n-$v/Cargo.toml"; : >"$w/$n-$v/src/lib.rs"
  for f in "$@"; do (cd "$w" && eval "$f"); done
  tar -czf "$MIRROR/$n/$n-$v.crate" -C "$w" "$n-$v" 2>/dev/null; index_add "$n" "$v" false
  sha256sum "$MIRROR/$n/$n-$v.crate" | cut -d' ' -f1
}
INDEX="$T/index"
index_add() { # nom version yanked : ajoute une ligne à l'index sparse factice (même arborescence que crates.io)
  local n="$1" p; case ${#n} in 1|2) p="${#n}/$n";; 3) p="3/${n:0:1}/$n";; *) p="${n:0:2}/${n:2:2}/$n";; esac
  mkdir -p "$(dirname "$INDEX/$p")"; printf '{"name":"%s","vers":"%s","deps":[],"cksum":"","features":{},"yanked":%s}\n' "$1" "$2" "$3" >>"$INDEX/$p"
}
CFGIF_SHA="$(mkcrate cfg-if 1.0.0)"
export CI_CRATES_URL="file://$MIRROR" CI_INDEX_URL="file://$INDEX"
newpr() { # n message commande... : crée la branche de PR n depuis main, applique la commande, pousse refs/pull/n/head
  local n="$1" m="$2"; shift 2
  git checkout -q -b "pr$n" main; "$@"; git add -A; git commit -qm "$m"; git push -q origin "HEAD:refs/pull/$n/head"; git checkout -q main
}
# PR 2 : ajoute des règles Catala ; PR 3 : un répertoire regles/ sans fichier .catala_fr
newpr 2 regles sh -c 'mkdir regles; echo "# règle factice" >regles/x.catala_fr'
newpr 3 vide sh -c 'mkdir regles; : >regles/.gitkeep'
# PR 4 : toolchain à chemin ; 20..27 : sources Cargo ; 28 : deny.toml de PR piégé
newpr 4 evil sh -c "printf '[toolchain]\npath = \"/opt/evil\"\n' >rust-toolchain.toml"
LOCK_OK='version = 4

[[package]]
name = "cfg-if"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "'"$CFGIF_SHA"'"
'
newpr 20 lockgit sh -c "printf '%s\n[[package]]\nname = \"x\"\nversion = \"0.1.0\"\nsource = \"git+http://127.0.0.1:8001/x#abc\"\n' '$LOCK_OK' >Cargo.lock"
newpr 21 lockreg sh -c "printf '%s\n[[package]]\nname = \"y\"\nversion = \"0.1.0\"\nsource = \"registry+https://evil.example/index\"\n' '$LOCK_OK' >Cargo.lock"
newpr 22 lockok sh -c "printf '%s' '$LOCK_OK' >Cargo.lock; printf '[package]\nname = \"a\"\nversion = \"0.1.0\"\n\n[dependencies]\ncfg-if = \"1\"\nlocal = { path = \"../local\" }\n\n[patch.crates-io]\ncfg-if = { path = \"vendor/cfg-if\" }\n' >Cargo.toml"
newpr 23 tomlgit sh -c "mkdir -p sub; printf '[package]\nname = \"b\"\nversion = \"0.1.0\"\n[dependencies]\nx = { git = \"http://localhost:8001/x\" }\n' >sub/Cargo.toml"
newpr 24 tomlreg sh -c "printf '[package]\nname = \"c\"\nversion = \"0.1.0\"\n[dependencies.x]\nversion = \"1\"\nregistry-index = \"http://127.0.0.1/\"\n' >Cargo.toml"
newpr 25 tomlpatch sh -c "printf '[package]\nname = \"d\"\nversion = \"0.1.0\"\n[patch.\"http://127.0.0.1:8001/r\"]\nx = { path = \"x\" }\n' >Cargo.toml"
newpr 26 locklink sh -c "ln -s /etc/passwd Cargo.lock"
newpr 27 tomldotted sh -c "printf '[package]\nname = \"e\"\nversion = \"0.1.0\"\n[dependencies]\nx.git = \"http://127.0.0.1/\"\n' >Cargo.toml"
newpr 29 tomlechappe sh -c "printf '[package]\nname = \"f\"\nversion = \"0.1.0\"\n[dependencies]\ny = { \"gi\\\\u0074\" = \"http://127.0.0.1:8001/a\" }\n' >Cargo.toml"
newpr 30 cargoconfig sh -c "mkdir -p .cargo; printf '[source.crates-io]\nreplace-with = \"x\"\n' >.cargo/config.toml"
newpr 28 denypiege sh -c "printf '[advisories]\ndb-urls = [\"http://127.0.0.1:8001/db\"]\n' >deny.toml"

# factices
mkdir -p "$T/bin"
# gh factice. Environnement : GH_ASSOC (auteur de la PR, MEMBER par défaut), GH_HEAD_REPO (dépôt de tête,
# « null » pour un fork supprimé), GH_HEAD (tête forcée), GH_BASE, GH_COMMENTS (tableau JSON de commentaires,
# filtré par le vrai --jq du script).
cat >"$T/bin/gh" <<FAKE
#!/bin/sh
echo "gh \$*" >>"$T/gh.log"
case "\$*" in
  "api repos/"*/pulls/*)
    n=\${2##*/}
    sha=\${GH_HEAD:-\$(git --git-dir="$T/origin.git" rev-parse refs/pull/\$n/head)}
    hr=\${GH_HEAD_REPO-$R}
    if [ "\$hr" = null ]; then hj=null; else hj="{\"full_name\":\"\$hr\"}"; fi
    printf '{"head":{"sha":"%s","repo":%s},"base":{"ref":"%s","repo":{"full_name":"%s"}},"author_association":"%s"}\n' \
      "\$sha" "\$hj" "\${GH_BASE-main}" "\${GH_BASE_REPO:-$R}" "\${GH_ASSOC-MEMBER}";;
  *"/comments "*)
    while [ "\$1" != --jq ]; do shift; done
    printf '%s' "\${GH_COMMENTS:-[]}" | jq -r "\$2";;
  *--body-file*) while [ "\$1" != --body-file ]; do shift; done; cp "\$2" "$T/comment.md";;
esac
exit 0
FAKE
cat >"$T/bin/rustup" <<'FAKE'
#!/bin/sh
[ "$1" = run ] && echo "host: x86_64-unknown-linux-gnu"; exit 0
FAKE
# cargo-deny factice (récupération de la base d'avis, HORS bac à sable) : échoue selon $FETCH_MODE.
# Il journalise ses arguments, le deny.toml reçu, son répertoire courant et son environnement.
cat >"$T/bin/cargo-deny" <<FAKE
#!/bin/sh
echo "\$*" >>"$T/deny.args"; pwd >>"$T/deny.cwd"; env >"$T/deny.env"
echo "attempt" >>"$T/fetch.count"
FETCH_MODE="\$(cat "$T/fetch.mode" 2>/dev/null)"   # env -i côté script : le mode passe par un fichier
prev=""; for a in "\$@"; do [ "\$prev" = --config ] && cat "\$a" >>"$T/deny.seen"; prev="\$a"; done
case "\$FETCH_MODE" in
  net) echo "error: failed to fetch: Connection reset by peer" ; exit 101;;
  lock) echo "error: invalid configuration"; exit 101;;
  flaky) [ "\$(wc -l <"$T/fetch.count")" -ge 3 ] && exit 0; echo "curl: (56) Recv failure: Connection reset by peer"; exit 101;;
esac
exit 0
FAKE
# cargo factice sur l'hôte : ne doit JAMAIS être appelé (aucun manifeste de la PR interprété hors bac à sable)
printf '#!/bin/sh\necho "$*" >>"%s/cargo.hote"\nexit 0\n' "$T" >"$T/bin/cargo"
# bwrap factice (gates seulement) : échoue selon $GATE_MODE. Il journalise ses arguments et ses descripteurs.
cat >"$T/bin/bwrap" <<FAKE
#!/bin/sh
echo "\$*" >>"$T/bwrap.log"
ls /proc/\$\$/fd >>"$T/bwrap.fds"; readlink /proc/\$\$/fd/255 >>"$T/bwrap.fds"
case "\${GATE_MODE:-ok}" in
  evil) printf 'error: piège \033[31mrouge\033[0m \342\200\256tixe\342\200\254 lar\342\200\213geur \001\007 fin\n'; exit 1;;
esac
exit 0
FAKE
chmod +x "$T"/bin/*
export PATH="$T/bin:$PATH" CI_RETRY_DELAYS="0 0 0" XDG_DATA_HOME="$T/xdg"
unset CATALA_TOOLCHAIN GH_ASSOC GH_HEAD_REPO GH_HEAD GH_BASE GH_BASE_REPO GH_COMMENTS

run() { # mode [pr] [arguments...] -> renseigne RC, remet les journaux à zéro
  local mode="$1" pr="${2:-1}"; shift 2 2>/dev/null || shift $#
  : >"$T/gh.log"; : >"$T/fetch.count"; : >"$T/bwrap.log"; : >"$T/deny.seen"; : >"$T/bwrap.fds"; : >"$T/deny.args"; : >"$T/deny.cwd"; rm -f "$T/comment.md"
  echo "$mode" >"$T/fetch.mode"
  FETCH_MODE="$mode" bash scripts/internal-ci.sh "$pr" "$@" >"$T/out" 2>&1; RC=$?
}
nothing_ran() { # aucun bac à sable, aucun statut, aucun commentaire, aucun worktree
  [ ! -s "$T/bwrap.log" ] && ! grep -q 'statuses\|pr comment' "$T/gh.log" && [ ! -e .wt/ci-"$1" ]
}

# --- B1 : barrière d'exécution --------------------------------------------------------------------------
for a in CONTRIBUTOR FIRST_TIME_CONTRIBUTOR FIRST_TIMER NONE MANNEQUIN ""; do
  GH_ASSOC="$a" run ok 1
  [ "$RC" = 5 ] && nothing_ran 1 && grep -q 'refusée' "$T/out" && ok "auteur « ${a:-vide} » : refus (5), rien lancé ni publié" || bad "auteur $a rc=$RC"
done
GH_HEAD_REPO=quelquun/libre-paie run ok 1
[ "$RC" = 5 ] && nothing_ran 1 && ok "fork d'un MEMBER : refus (5), rien lancé" || bad "fork rc=$RC"
GH_HEAD_REPO=null run ok 1
[ "$RC" = 5 ] && nothing_ran 1 && ok "fork supprimé (head.repo null) : refus (5)" || bad "fork supprimé rc=$RC"
# refus avant tout fetch git : la tête de la PR n'est même pas récupérée
GH_ASSOC=NONE run ok 1
! grep -q 'pull/1/head' "$T/out" && [ "$(git for-each-ref refs/remotes | wc -l)" -ge 0 ] && ok "refus : aucun appel autre que la lecture de la PR et des commentaires" \
  || bad "refus trop tardif"
grep -vq '^gh api repos/'"$R"'/pulls/1$\|^gh api --paginate repos/'"$R"'/issues/1/comments ' "$T/gh.log" && bad "appels gh inattendus : $(cat "$T/gh.log")" || ok "refus : seules la PR et ses commentaires sont lus"
for a in OWNER MEMBER COLLABORATOR; do
  GH_ASSOC=$a run ok 1
  [ "$RC" = 0 ] && [ -s "$T/fetch.count" ] && [ -s "$T/bwrap.log" ] && ok "contrôle positif : auteur $a de confiance, CI lancée" || bad "auteur $a rc=$RC"
done
# Exception : commentaire d'un OWNER ou d'un MEMBER, ligne exacte « CI autorisée <sha40> » = tête courante.
cj() { jq -cn --arg a "$1" --arg b "$2" '[{"author_association":"NONE","body":("CI autorisée " + $ENV.SHA)},{"author_association":$a,"body":$b}]'; }
export SHA
for a in OWNER MEMBER; do
  GH_ASSOC=NONE GH_HEAD_REPO=autre/fork GH_COMMENTS="$(cj "$a" "Relu.
CI autorisée $SHA
merci")" run ok 1
  [ "$RC" = 0 ] && [ -s "$T/fetch.count" ] && ok "contrôle positif : fork autorisé par un $a pour la tête exacte" || bad "autorisation $a rc=$RC $(cat "$T/out")"
done
GH_ASSOC=NONE GH_COMMENTS="$(cj OWNER "CI autorisée $SHA"$'\r')" run ok 1
[ "$RC" = 0 ] && ok "autorisation avec fin de ligne CRLF acceptée" || bad "crlf rc=$RC"
OTHER="$(git rev-parse HEAD~0 | tr 0-9a-f 1-9a-f0 | cut -c1-40)"
declare -A PIEGES=(
  [collaborateur]="COLLABORATOR|CI autorisée $SHA"
  [contributeur]="CONTRIBUTOR|CI autorisée $SHA"
  [autre_sha]="OWNER|CI autorisée $OTHER"
  [sha_court]="OWNER|CI autorisée ${SHA:0:12}"
  [dans_phrase]="OWNER|ok : CI autorisée $SHA"
  [suffixe]="OWNER|CI autorisée $SHA stp"
  [majuscules]="OWNER|CI autorisée ${SHA^^}"
  [sans_accent]="OWNER|CI autorisee $SHA"
  [gras]="OWNER|**CI autorisée $SHA**"
)
for k in "${!PIEGES[@]}"; do
  v="${PIEGES[$k]}"
  GH_ASSOC=NONE GH_COMMENTS="$(cj "${v%%|*}" "${v#*|}")" run ok 1
  [ "$RC" = 5 ] && nothing_ran 1 && ok "autorisation piégée « $k » : refus (5)" || bad "piège $k rc=$RC"
done

# --- B2 : --sha -----------------------------------------------------------------------------------------
run ok 1 --sha "$SHA"
[ "$RC" = 0 ] && grep -q "statuses/$SHA" "$T/gh.log" && ! grep -q 'statuses/' <(grep -v "statuses/$SHA" "$T/gh.log") \
  && ok "contrôle positif : --sha = tête, statut publié sur ce SHA exact" || bad "--sha ok rc=$RC"
run ok 1 --sha "$OTHER"
[ "$RC" = 6 ] && nothing_ran 1 && ok "--sha différent de la tête : refus (6), rien lancé" || bad "--sha divergent rc=$RC"
for s in "${SHA:0:12}" "${SHA^^}" "../$SHA" ""; do
  run ok 1 --sha "$s"
  [ "$RC" = 2 ] && nothing_ran 1 && ok "--sha « ${s:0:16} » mal formé : refus (2)" || bad "--sha malformé $s rc=$RC"
done
# tête annoncée par GitHub mais absente d'origin (push concurrent) : jamais testée à sa place
GH_HEAD="$OTHER" run ok 1
[ "$RC" = 6 ] && [ ! -s "$T/bwrap.log" ] && ok "tête annoncée absente d'origin : refus (6), rien lancé" || bad "tête absente rc=$RC"

# --- L2 : tête et base validées -------------------------------------------------------------------------
for h in "${SHA:0:39}" "${SHA}0" "--upload-pack=x" "${SHA^^}"; do
  GH_HEAD="$h" run ok 1
  [ "$RC" = 2 ] && nothing_ran 1 && ok "tête « ${h:0:16} » invalide : refus (2)" || bad "tête $h rc=$RC"
done
for b in "-x" "main..x" "a b" "x~1" ""; do
  GH_BASE="$b" run ok 1
  [ "$RC" = 2 ] && nothing_ran 1 && ok "base « $b » invalide : refus (2)" || bad "base $b rc=$RC"
done
GH_BASE_REPO=autre/depot run ok 1
[ "$RC" = 2 ] && nothing_ran 1 && ok "PR qui ne vise pas le dépôt : refus (2)" || bad "base repo rc=$RC"

# --- H1 : sources Cargo et deny.toml de main ------------------------------------------------------------
# Analyse TOML des sources (lib/cargo_sources.py) appelée directement : un cas par contournement connu.
# src_case <attendu 0|1> <nom> <fichier> <contenu> [<fichier> <contenu>]...
src_case() {
  local want="$1" name="$2" d; shift 2
  d="$(mktemp -d "$T/src.XXXX")"
  while [ $# -ge 2 ]; do mkdir -p "$(dirname "$d/$1")"; printf '%s\n' "$2" >"$d/$1"; shift 2; done
  (cd / && python3 -I -B "$T/repo/scripts/lib/cargo_sources.py" check "$d" >/dev/null 2>"$T/src.err"); local rc=$?
  if [ "$want" = 1 ]; then [ "$rc" = 1 ] && ok "sources : « $name » refusé ($(head -c 90 "$T/src.err"))" || bad "sources : « $name » accepté (rc=$rc)"
  else [ "$rc" = 0 ] && ok "sources (contrôle) : « $name » accepté" || bad "sources : « $name » refusé à tort : $(cat "$T/src.err")"; fi
}
M='[package]
name = "a"
version = "0.1.0"
'
# Cargo.toml : échappements unicode, clés entre guillemets, clés pointées, tables en ligne, tableaux de tables
src_case 1 'table en ligne "gi\u0074"'     Cargo.toml "$M"'[dependencies]
y = { "gi\u0074" = "http://127.0.0.1:8001/a" }'
src_case 1 'clé pointée y."gi\u0074"'      Cargo.toml "$M"'[dependencies]
y."gi\u0074" = "http://127.0.0.1:8001/a"'
src_case 1 '"regis\u0074ry" en ligne'      Cargo.toml "$M"'[dependencies]
y = { version = "1", "regis\u0074ry" = "evil" }'
src_case 1 '"registry-ind\u0065x"'         Cargo.toml "$M"'[dependencies]
y = { version = "1", "registry-ind\u0065x" = "http://127.0.0.1/" }'
src_case 1 'clé "git" entre guillemets'    Cargo.toml "$M"'[dependencies]
y = { "git" = "http://127.0.0.1/a" }'
src_case 1 "clé 'git' littérale"           Cargo.toml "$M""[dependencies]
y = { 'git' = 'http://127.0.0.1/a' }"
src_case 1 'table [dependencies.y] git'    Cargo.toml "$M"'[dependencies.y]
git = "http://127.0.0.1/a"'
src_case 1 'dépendance de cible'           Cargo.toml "$M"'[target."cfg(unix)".dependencies]
y = { git = "http://127.0.0.1/a" }'
src_case 1 'workspace.dependencies'        Cargo.toml '[workspace]
members = []
[workspace.dependencies]
y = { "\u0067it" = "http://127.0.0.1/a" }'
src_case 1 'tableau de tables [[x]]'       Cargo.toml "$M"'[[package.metadata.x]]
registry = "http://127.0.0.1/"'
src_case 1 'tableau en ligne de tables'    Cargo.toml "$M"'[package.metadata]
x = [{ a = 1 }, { "gi\u0074" = "http://127.0.0.1/" }]'
src_case 1 'sous-crate'                    sub/Cargo.toml "$M"'[dependencies]
x = { git = "http://localhost:8001/x" }'
src_case 1 '[patch."http://…"]'            Cargo.toml "$M"'[patch."http://127.0.0.1:8001/r"]
x = { path = "x" }'
src_case 1 'patch en clé pointée (sommet)' Cargo.toml 'patch."https://x.example".y = { path = "y" }
'"$M"
src_case 1 '[source] dans Cargo.toml'      Cargo.toml "$M"'[source.crates-io]
replace-with = "x"'
src_case 1 '"sour\u0063e" en table'        Cargo.toml "$M"'["sour\u0063e".crates-io]
replace-with = "x"'
src_case 1 '[replace]'                     Cargo.toml "$M"'[replace]
"foo:1.0.0" = { path = "foo" }'
src_case 1 'TOML invalide'                 Cargo.toml '[dependencies'
src_case 1 'clé dupliquée'                 Cargo.toml "$M"'[dependencies]
y = "1"
y = { git = "http://127.0.0.1/" }'
# Cargo.lock
L='version = 4

[[package]]
name = "cfg-if"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "baf1de4339761588bc0a6a1b4bf5e4e8b6f1b4e1f7c8c7b6a5d4c3b2a1f0e9d8"
'
src_case 1 'lock : "source" entre guillemets' Cargo.lock "$L"'
[[package]]
name = "x"
version = "0.1.0"
"source" = "git+http://127.0.0.1:8001/x#abc"'
src_case 1 'lock : "sour\u0063e" échappé'   Cargo.lock "$L"'
[[package]]
name = "x"
version = "0.1.0"
"sour\u0063e" = "git+http://127.0.0.1:8001/x#abc"'
src_case 1 'lock : autre registre'          Cargo.lock "$L"'
[[package]]
name = "x"
version = "0.1.0"
source = "registry+https://evil.example/index"'
src_case 1 'lock : sparse (chaîne différente)' Cargo.lock "$L"'
[[package]]
name = "x"
version = "0.1.0"
source = "sparse+https://index.crates.io/"'
src_case 1 'lock : clé inconnue au paquet'  Cargo.lock "$L"'
[[package]]
name = "x"
version = "0.1.0"
replace = "y 0.1.0 (git+http://127.0.0.1/y)"'
src_case 1 'lock : dépendance git'          Cargo.lock "$L"'
[[package]]
name = "x"
version = "0.1.0"
dependencies = ["y 0.1.0 (git+http://127.0.0.1/y#abc)"]'
src_case 1 'lock : paquets en tableau en ligne' Cargo.lock 'version = 4
package = [{ name = "x", version = "1.0.0", source = "git+http://127.0.0.1/x#abc" }]'
src_case 1 'lock : clé inconnue au sommet'  Cargo.lock "$L"'
[source.x]
registry = "http://127.0.0.1/"'
src_case 1 'lock : patch.unused git'        Cargo.lock "$L"'
[[patch.unused]]
name = "x"
version = "0.1.0"
source = "git+http://127.0.0.1/x#abc"'
# .cargo/config.toml de la PR (masqué pendant le fetch, refusé quand même)
src_case 1 'config : [source] remplacé'     .cargo/config.toml '[source.crates-io]
replace-with = "evil"
[source.evil]
registry = "http://127.0.0.1:8001/"'
src_case 1 'config : [registries]'          .cargo/config.toml '[registries.x]
index = "http://127.0.0.1/"'
src_case 1 'config : "patch"."http://…"'    .cargo/config '["p\u0061tch"."http://127.0.0.1/"]
x = { path = "x" }'
# contrôles positifs
src_case 0 'crates.io, path, patch.crates-io, valeur qui cite "git ="' Cargo.toml "$M"'description = "pas de git = ici"
[dependencies]
cfg-if = "1"
local = { path = "../local" }
[patch.crates-io]
cfg-if = { path = "vendor/cfg-if" }' Cargo.lock "$L"
src_case 0 '[patch."\u0063rates-io"] (= crates-io)' Cargo.toml "$M"'[patch."\u0063rates-io"]
cfg-if = { path = "v" }'
src_case 0 'membre du workspace sans source' Cargo.lock "$L"'
[[package]]
name = "a"
version = "0.1.0"
dependencies = ["cfg-if"]'
src_case 0 'config : [build] seul'           .cargo/config.toml '[build]
jobs = 2'
[ -f "$SRC/../Cargo.lock" ] && src_case 0 'Cargo.lock réel du dépôt' Cargo.lock "$(cat "$SRC/../Cargo.lock")" Cargo.toml "$(cat "$SRC/../Cargo.toml")"
d="$(mktemp -d "$T/src.XXXX")"; ln -s /etc/passwd "$d/Cargo.toml"
(cd / && python3 -I -B "$T/repo/scripts/lib/cargo_sources.py" check "$d" 2>/dev/null); [ $? = 1 ] && ok "sources : Cargo.toml en lien symbolique refusé" || bad "lien Cargo.toml"
d="$(mktemp -d "$T/src.XXXX")"; printf '\xff\xfe' >"$d/Cargo.toml"
(cd / && python3 -I -B "$T/repo/scripts/lib/cargo_sources.py" check "$d" 2>/dev/null); [ $? = 1 ] && ok "sources : UTF-8 invalide refusé" || bad "utf8"

# Fetch de confiance appelé directement : seul le verrou compte, sommes vérifiées, archives contrôlées.
PY="$T/repo/scripts/lib/cargo_sources.py"
printf '[advisories]\nyanked = "deny"\n' >"$T/deny-deny.toml"; printf '[advisories]\nyanked = "warn"\n' >"$T/deny-warn.toml"
printf '[advisories]\nyanked = "allow"\n' >"$T/deny-allow.toml"; printf '[advisories]\nyanked = "peut-etre"\n' >"$T/deny-bizarre.toml"
fetch_case() { # attendu nom arbre -> lance fetch avec un cache et un vendor neufs
  local want="$1" name="$2" d="$3" rc
  chmod -R u+w "$T/fv" 2>/dev/null; rm -rf "$T/fc" "$T/fv"
  (cd / && python3 -I -B "$PY" fetch "$d" "$T/fc" "$T/fv" "${DENYF:-$T/deny-deny.toml}" >"$T/fetch.out" 2>"$T/fetch.err"); rc=$?
  if [ "$want" = 1 ]; then [ "$rc" = 1 ] && ok "fetch : « $name » refusé ($(head -c 80 "$T/fetch.err"))" || bad "fetch : « $name » accepté (rc=$rc)"
  else [ "$rc" = 0 ] && ok "fetch (contrôle) : « $name » accepté" || bad "fetch : « $name » refusé à tort : $(cat "$T/fetch.err")"; fi
}
lockof() { # nom version sha -> Cargo.lock d'un paquet crates.io
  printf 'version = 4\n\n[[package]]\nname = "%s"\nversion = "%s"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "%s"\n' "$1" "$2" "$3"
}
d="$(mktemp -d "$T/ft.XXXX")"; lockof cfg-if 1.0.0 "$CFGIF_SHA" >"$d/Cargo.lock"
printf '[package]\nname = "p"\nversion = "0.1.0"\n[dependencies]\ncfg-if = "1"\ndehors = { path = "%s/dehors" }\n' "$T" >"$d/Cargo.toml"
fetch_case 0 "verrou crates.io, manifeste avec path hors de l'arbre" "$d"
[ "$(ls "$T/fv")" = "$CFGIF_SHA" ] && grep -q "\"package\": \"$CFGIF_SHA\"" "$T/fv/$CFGIF_SHA/.cargo-checksum.json" && [ -f "$T/fc/$CFGIF_SHA.crate" ] \
  && ok "fetch : vendor = paquets du verrou seulement, checksum de cargo, cache adressé par contenu" || bad "vendor : $(ls "$T/fv")"
# cache empoisonné sous le bon nom : revérifié, retéléchargé, jamais extrait tel quel
mkdir -p "$T/fc2"; echo poison >"$T/fc2/$CFGIF_SHA.crate"; rm -rf "$T/fv2"
(cd / && python3 -I -B "$PY" fetch "$d" "$T/fc2" "$T/fv2" "$T/deny-deny.toml" >/dev/null 2>&1) && [ -f "$T/fv2/$CFGIF_SHA/Cargo.toml" ] \
  && [ "$(sha256sum <"$T/fc2/$CFGIF_SHA.crate" | cut -d' ' -f1)" = "$CFGIF_SHA" ] && ok "fetch : cache empoisonné détecté par sha256 et remplacé" || bad "cache empoisonné"
d="$(mktemp -d "$T/ft.XXXX")"; lockof cfg-if 1.0.0 "$(printf '%064d' 0)" >"$d/Cargo.lock"
fetch_case 1 "somme du verrou différente de crates.io" "$d"
TRAV_SHA="$(mkcrate trav 1.0.0 'mkdir -p x; echo evil >x/f; tar -czf /dev/null x' 'ln -s /etc/passwd trav-1.0.0/lien')"
d="$(mktemp -d "$T/ft.XXXX")"; lockof trav 1.0.0 "$TRAV_SHA" >"$d/Cargo.lock"
fetch_case 1 "archive avec lien symbolique" "$d"
w="$(mktemp -d "$T/crate.XXXX")"; mkdir -p "$w/out-1.0.0" "$MIRROR/out"; echo x >"$w/evil"; echo '[package]' >"$w/out-1.0.0/Cargo.toml"
tar -czf "$MIRROR/out/out-1.0.0.crate" -C "$w" out-1.0.0 evil; OUT_SHA="$(sha256sum "$MIRROR/out/out-1.0.0.crate" | cut -d' ' -f1)"
d="$(mktemp -d "$T/ft.XXXX")"; lockof out 1.0.0 "$OUT_SHA" >"$d/Cargo.lock"
fetch_case 1 "archive avec une entrée hors de nom-version/" "$d"
d="$(mktemp -d "$T/ft.XXXX")"; lockof '../../etc' 1.0.0 "$CFGIF_SHA" >"$d/Cargo.lock"
fetch_case 1 "nom de paquet ../../etc" "$d"
d="$(mktemp -d "$T/ft.XXXX")"; lockof cfg-if '1.0.0/../../x' "$CFGIF_SHA" >"$d/Cargo.lock"
fetch_case 1 "version 1.0.0/../../x" "$d"
d="$(mktemp -d "$T/ft.XXXX")"; printf 'version = 4\n\n[[package]]\nname = "cfg-if"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n' >"$d/Cargo.lock"
fetch_case 1 "paquet crates.io sans checksum" "$d"
d="$(mktemp -d "$T/ft.XXXX")"; lockof cfg-if 1.0.0 "$CFGIF_SHA" >"$d/Cargo.lock"
CI_CRATES_URL=http://127.0.0.1:1/crates fetch_case 1 "URL de téléchargement autre que crates.io" "$d"
CI_INDEX_URL=http://127.0.0.1:1/index fetch_case 1 "URL d'index autre que crates.io" "$d"
# crates retirés (yanked) : contrôlés ici selon advisories.yanked du deny.toml de main
RET_SHA="$(mkcrate retire 1.0.0)"; sed -i 's/"vers":"1.0.0","deps":\[\],"cksum":"","features":{},"yanked":false/&X/; s/falseX/true/' "$INDEX/re/ti/retire"
d="$(mktemp -d "$T/ft.XXXX")"; lockof retire 1.0.0 "$RET_SHA" >"$d/Cargo.lock"
fetch_case 1 "crate retiré, yanked = deny sur main" "$d"
DENYF="$T/deny-warn.toml" fetch_case 0 "crate retiré, yanked = warn sur main" "$d"
grep -q 'avertissement : crate retiré' "$T/fetch.out" && ok "yanked = warn : avertissement dans le journal" || bad "pas d'avertissement yanked"
DENYF="$T/deny-allow.toml" fetch_case 0 "crate retiré, yanked = allow sur main" "$d"
DENYF="$T/deny-bizarre.toml" fetch_case 1 "advisories.yanked inconnu sur main" "$d"
d="$(mktemp -d "$T/ft.XXXX")"; lockof cfg-if 1.0.0 "$CFGIF_SHA" >"$d/Cargo.lock"
fetch_case 0 "contrôle : crate non retiré, yanked = deny" "$d"
d="$(mktemp -d "$T/ft.XXXX")"; NOIDX_SHA="$(mkcrate sansindex 1.0.0)"; rm -f "$INDEX/sa/ns/sansindex"; lockof sansindex 1.0.0 "$NOIDX_SHA" >"$d/Cargo.lock"
fetch_case 1 "crate absent de l'index" "$d"
d="$(mktemp -d "$T/ft.XXXX")"; printf '[package]\nname = "p"\nversion = "0.1.0"\n' >"$d/Cargo.toml"
fetch_case 0 "sans Cargo.lock : rien à récupérer" "$d"
# --- Extraction : traversée tar et archives hostiles (revue 4) -----------------------------------------
# mktar nom version spec : archive fabriquée par tarfile ; spec = entrées « chemin=contenu », « lien:chemin->cible »,
# « dur:chemin->cible », « car:chemin », « rep:chemin » ; affiche le sha256 et l'ajoute à l'index factice.
mktar() {
  python3 -I -B - "$MIRROR" "$1" "$2" "$3" <<'PY'
import hashlib, io, os, sys, tarfile
mirror, name, version, spec = sys.argv[1:5]
if spec.startswith("@"):
    spec = open(spec[1:]).read()
os.makedirs(f"{mirror}/{name}", exist_ok=True)
path = f"{mirror}/{name}/{name}-{version}.crate"
with tarfile.open(path, "w:gz", format=tarfile.GNU_FORMAT) as t:
    for e in [x for x in spec.split(";") if x]:
        ti = tarfile.TarInfo()
        if e.startswith("lien:") or e.startswith("dur:"):
            kind, rest = e.split(":", 1); ti.name, ti.linkname = rest.split("->")
            ti.type = tarfile.SYMTYPE if kind == "lien" else tarfile.LNKTYPE; t.addfile(ti)
        elif e.startswith("car:"):
            ti.name = e[4:]; ti.type = tarfile.CHRTYPE; t.addfile(ti)
        elif e.startswith("rep:"):
            ti.name = e[4:]; ti.type = tarfile.DIRTYPE; ti.mode = 0o755; t.addfile(ti)
        else:
            ti.name, data = e.split("=", 1); data = data.encode(); ti.size = len(data); t.addfile(ti, io.BytesIO(data))
print(hashlib.sha256(open(path, "rb").read()).hexdigest())
PY
  index_add "$1" "$2" false
}
tar_case() { # attendu nom spec [motif-attendu]
  local want="$1" what="$2" sha d; sha="$(mktar trv 1.0.0 "$3")"; d="$(mktemp -d "$T/ft.XXXX")"; lockof trv 1.0.0 "$sha" >"$d/Cargo.lock"
  sed -i '/"name":"trv"/d' "$INDEX/3/t/trv" 2>/dev/null; index_add trv 1.0.0 false
  fetch_case "$want" "$what" "$d"
  if [ "$want" = 1 ]; then ! grep -q 'Traceback' "$T/fetch.err" && ok "  motif lisible, sans trace Python" || bad "trace Python : $(tail -1 "$T/fetch.err")"; fi
}
OKF='trv-1.0.0/Cargo.toml=[package];trv-1.0.0/src/lib.rs=ok'
tar_case 0 "archive saine (contrôle)" "rep:trv-1.0.0/;$OKF"
tar_case 1 "../ dans le préfixe (trv-1.0.0/../x)" "$OKF;trv-1.0.0/../x=evil"
tar_case 1 "./ en tête (./trv-1.0.0/x)" "$OKF;./trv-1.0.0/x=evil"
tar_case 1 "composant . (trv-1.0.0/./x)" "$OKF;trv-1.0.0/./x=evil"
tar_case 1 "composant vide (trv-1.0.0//x)" "$OKF;trv-1.0.0//x=evil"
tar_case 1 "chemin absolu" "$OKF;/opt/evil=evil"
tar_case 1 "préfixe voisin (trv-1.0.0x/)" "$OKF;trv-1.0.0x/a=evil"
tar_case 1 "lien symbolique" "$OKF;lien:trv-1.0.0/l->/etc/passwd"
tar_case 1 "lien matériel" "$OKF;dur:trv-1.0.0/l->trv-1.0.0/src/lib.rs"
tar_case 1 "périphérique caractère" "$OKF;car:trv-1.0.0/c"
tar_case 1 "entrée en double" "$OKF;trv-1.0.0/src/lib.rs=bis"
tar_case 1 "sans Cargo.toml" "trv-1.0.0/src/lib.rs=ok"
# Le cas de la revue (4) : zzz réécrit aaa par zzz-1.0.0/../aaa-1.0.0/… ; contrôle : les deux sains passent.
AAA_SHA="$(mktar aaa 1.0.0 'aaa-1.0.0/Cargo.toml=[package];aaa-1.0.0/src/lib.rs=texte-de-aaa')"
ZZZ_OK="$(mktar zzz 1.0.0 'zzz-1.0.0/Cargo.toml=[package];zzz-1.0.0/src/lib.rs=texte-de-zzz')"
d="$(mktemp -d "$T/ft.XXXX")"; { lockof aaa 1.0.0 "$AAA_SHA"; printf '\n[[package]]\nname = "zzz"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "%s"\n' "$ZZZ_OK"; } >"$d/Cargo.lock"
fetch_case 0 "aaa et zzz sains (contrôle)" "$d"
grep -q texte-de-aaa "$T/fv/$AAA_SHA/src/lib.rs" && grep -q texte-de-zzz "$T/fv/$ZZZ_OK/src/lib.rs" && ok "  chaque crate dans vendor/<sha256>/, contenu intact" || bad "contenu aaa/zzz"
python3 -I -B -c 'import json,sys; d=json.load(open(sys.argv[1])); sys.exit(0 if d["package"]==sys.argv[2] and set(d["files"])=={"Cargo.toml","src/lib.rs"} else 1)' "$T/fv/$AAA_SHA/.cargo-checksum.json" "$AAA_SHA" \
  && ok "  .cargo-checksum.json somme chaque fichier : cargo vérifie le vendor lui-même" || bad "checksum json"
[ "$(stat -c %a "$T/fv/$AAA_SHA")" = 555 ] && [ "$(stat -c %a "$T/fv/$AAA_SHA/src/lib.rs")" = 444 ] && ok "  vendor verrouillé en lecture seule après extraction" || bad "vendor inscriptible"
sed -i '/"name":"zzz"/d' "$INDEX/3/z/zzz"
ZZZ_EVIL="$(mktar zzz 1.0.0 'zzz-1.0.0/Cargo.toml=[package];zzz-1.0.0/../aaa-1.0.0/src/lib.rs=texte-de-zzz')"
d="$(mktemp -d "$T/ft.XXXX")"; { lockof aaa 1.0.0 "$AAA_SHA"; printf '\n[[package]]\nname = "zzz"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "%s"\n' "$ZZZ_EVIL"; } >"$d/Cargo.lock"
fetch_case 1 "zzz-1.0.0/../aaa-1.0.0/src/lib.rs (revue 4)" "$d"
# archives invalides : refus explicite, sans trace Python
mktar trc 1.0.0 "trc-1.0.0/Cargo.toml=[package];trc-1.0.0/src/lib.rs=$(head -c 4000 /dev/urandom | base64 -w0)" >/dev/null
head -c 300 "$MIRROR/trc/trc-1.0.0.crate" >"$T/trc"; mv "$T/trc" "$MIRROR/trc/trc-1.0.0.crate"
d="$(mktemp -d "$T/ft.XXXX")"; lockof trc 1.0.0 "$(sha256sum "$MIRROR/trc/trc-1.0.0.crate" | cut -d' ' -f1)" >"$d/Cargo.lock"
fetch_case 1 "archive tronquée" "$d"; ! grep -q Traceback "$T/fetch.err" && ok "  motif lisible, sans trace Python" || bad "trace : $(tail -1 "$T/fetch.err")"
mkdir -p "$MIRROR/ngz"; echo "pas du gzip" >"$MIRROR/ngz/ngz-1.0.0.crate"; index_add ngz 1.0.0 false
d="$(mktemp -d "$T/ft.XXXX")"; lockof ngz 1.0.0 "$(sha256sum "$MIRROR/ngz/ngz-1.0.0.crate" | cut -d' ' -f1)" >"$d/Cargo.lock"
fetch_case 1 "archive qui n'est pas du gzip" "$d"; ! grep -q Traceback "$T/fetch.err" && ok "  motif lisible, sans trace Python" || bad "trace : $(tail -1 "$T/fetch.err")"
# plafond du nombre d'entrées (50 000)
python3 -I -B -c 'print(";".join(["trv-1.0.0/Cargo.toml=[package]"] + [f"rep:trv-1.0.0/d{i}/" for i in range(50001)]), end="")' >"$T/many.spec"
tar_case 1 "plus de 50 000 entrées" "@$T/many.spec"
# index illisible
mkdir -p "$INDEX/3/i"; printf '\xff\xfe' >"$INDEX/3/i/idx"; IDX_SHA="$(mktar idx 1.0.0 'idx-1.0.0/Cargo.toml=[package]')"; printf '\xff\xfe\n' >"$INDEX/3/i/idx"
d="$(mktemp -d "$T/ft.XXXX")"; lockof idx 1.0.0 "$IDX_SHA" >"$d/Cargo.lock"
fetch_case 1 "index en UTF-8 invalide" "$d"; ! grep -q Traceback "$T/fetch.err" && ok "  motif lisible, sans trace Python" || bad "trace : $(tail -1 "$T/fetch.err")"
# plusieurs Cargo.lock (catala-rust/) : union, mêmes contrôles
d="$(mktemp -d "$T/ft.XXXX")"; lockof cfg-if 1.0.0 "$CFGIF_SHA" >"$d/Cargo.lock"; mkdir -p "$d/catala-rust"; lockof aaa 1.0.0 "$AAA_SHA" >"$d/catala-rust/Cargo.lock"
fetch_case 0 "catala-rust/Cargo.lock : ses crates entrent dans le vendor" "$d"
[ -d "$T/fv/$AAA_SHA" ] && [ -d "$T/fv/$CFGIF_SHA" ] && ok "  union des verrous racine et catala-rust/" || bad "union des verrous"
printf '\n[[package]]\nname = "x"\nversion = "0.1.0"\nsource = "git+http://127.0.0.1:1/x#abc"\n' >>"$d/catala-rust/Cargo.lock"
fetch_case 1 "catala-rust/Cargo.lock avec une source git" "$d"
(cd / && python3 -I -B "$PY" check "$d" 2>/dev/null); [ $? = 1 ] && ok "check : catala-rust/Cargo.lock contrôlé aussi" || bad "check catala-rust"
d="$(mktemp -d "$T/ft.XXXX")"; lockof cfg-if 1.0.0 "$CFGIF_SHA" >"$d/Cargo.lock"; mkdir -p "$d/catala-rust"; lockof cfg-if 1.0.0 "$AAA_SHA" >"$d/catala-rust/Cargo.lock"
fetch_case 1 "deux verrous, deux checksums pour le même crate" "$d"

# os.walk échoue fermé sur un répertoire illisible (contrôle : le même arbre lisible est accepté)
d="$(mktemp -d "$T/ft.XXXX")"; mkdir -p "$d/a/b"; printf '[package]\nname = "p"\nversion = "0.1.0"\n' >"$d/a/b/Cargo.toml"
(cd / && python3 -I -B "$PY" check "$d" 2>/dev/null); [ $? = 0 ] && ok "check (contrôle) : arbre lisible accepté" || bad "arbre lisible refusé"
chmod 000 "$d/a"
if [ "$(id -u)" = 0 ]; then ok "check : répertoire illisible (SAUT, root lit tout)"
else (cd / && python3 -I -B "$PY" check "$d" 2>/dev/null); [ $? = 1 ] && ok "check : répertoire illisible refusé (échec fermé)" || bad "répertoire illisible accepté"; fi
chmod 755 "$d/a"

for n in 20 21 23 24 25 26 27 29 30; do
  run ok $n
  [ "$RC" = 2 ] && [ ! -s "$T/fetch.count" ] && grep -q 'sources Cargo refusées' "$T/out" \
    && ok "PR $n : source Cargo hors crates.io refusée avant tout fetch" || bad "sources PR $n rc=$RC $(tail -2 "$T/out")"
done
run ok 22
[ "$RC" = 0 ] && [ -s "$T/fetch.count" ] && ok "contrôle positif : crates.io, path et [patch.crates-io] acceptés" || bad "sources ok rc=$RC $(tail -3 "$T/out")"
run ok 28
grep -q 'deny-de-main' "$T/deny.seen" && ! grep -q '8001' "$T/deny.seen" && grep -q -- "--config $T/repo/.orch/ci-deny-main-28.toml fetch db" "$T/deny.args" \
  && ok "la base d'avis est récupérée avec le deny.toml de main, pas celui de la PR" || bad "deny main : $(cat "$T/deny.seen" "$T/deny.args")"
grep -qx "$T/repo/.orch/ci-run-28/base-avis" "$T/deny.cwd" && ! grep -q 'GH_TOKEN\|SSH_AUTH_SOCK' "$T/deny.env" \
  && ok "cargo-deny tourne sur un manifeste synthétique, environnement vidé" || bad "cwd deny : $(cat "$T/deny.cwd")"

# --- Fetch de confiance : aucun manifeste de la PR n'est interprété avec le réseau ----------------------
run ok 22
[ "$RC" = 0 ] && [ ! -e "$T/cargo.hote" ] && ! grep -q -- '--share-net' "$T/bwrap.log" \
  && ok "fetch : cargo jamais lancé sur l'hôte, aucun bac à sable avec réseau" || bad "fetch hôte : $(cat "$T/cargo.hote" 2>/dev/null) rc=$RC $(tail -3 "$T/out")"
# Contournements de la revue (3) : path absolu, path en .., workspace.members absolu, lien qui sort de l'arbre.
# Chacun désigne un manifeste qui déclare une source git ; le fetch ne le lit jamais, les gates ne le voient pas.
mkdir -p "$T/dehors/src"; : >"$T/dehors/src/lib.rs"
printf '[package]\nname = "dehors"\nversion = "0.1.0"\n[dependencies]\nz = { git = "http://127.0.0.1:1/a" }\n' >"$T/dehors/Cargo.toml"
DEH='[package]\nname = "p"\nversion = "0.1.0"\n'
newpr 40 pathabs sh -c "printf '$DEH[dependencies]\ndehors = { path = \"$T/dehors\" }\n' >Cargo.toml"
newpr 41 pathpoints sh -c "printf '$DEH[dependencies]\ndehors = { path = \"../../../../../../../..$T/dehors\" }\n' >Cargo.toml"
newpr 42 membres sh -c "printf '[workspace]\nmembers = [\"$T/dehors\"]\n' >Cargo.toml"
newpr 43 lien sh -c "ln -s '$T/dehors' lien; printf '$DEH[dependencies]\ndehors = { path = \"lien\" }\n' >Cargo.toml"
for n in 40 41 42 43; do
  run ok $n
  [ ! -e "$T/cargo.hote" ] && [ -s "$T/fetch.count" ] && ! grep -q '127.0.0.1:1' "$T/deny.args" "$T/out" \
    && ! grep -q -- "$T/dehors" "$T/bwrap.log" \
    && ok "PR $n (revue 3) : le manifeste hors de l'arbre n'est lu par personne pendant le fetch, ni monté" || bad "PR $n rc=$RC"
done

# --- H2 : CARGO_HOME en lecture seule pendant les gates -------------------------------------------------
run ok 1
gates="$(cat "$T/bwrap.log")"
RUNP="$T/repo/.orch/ci-run-1"
[ -n "$gates" ] && grep -q -- "--ro-bind $RUNP/cargo-home /cargo-home" <<<"$gates" && grep -q -- "--ro-bind $RUNP/vendor /vendor" <<<"$gates" \
  && ok "gates : CARGO_HOME de confiance et vendor en lecture seule" || bad "gates CARGO_HOME : $gates"
! grep -q -- "ci-cargo-home" <<<"$gates" && ok "gates : le cache partagé (crates, base d'avis) n'est jamais monté" || bad "cache partagé monté"
grep -q -- "--bind $RUNP/advisory-dbs /cargo-home/advisory-dbs" <<<"$gates" && ok "gates : seule une copie jetable de la base d'avis est inscriptible" || bad "advisory copie"
grep -q -- "--tmpfs /work/.cargo" <<<"$gates" && ok "gates : le .cargo/ de la PR est masqué" || bad ".cargo non masqué"
grep -q -- "--bind $T/repo/target-ci/pr1 /target" <<<"$gates" && ok "gates : seul le target de la PR est inscriptible (hors worktree)" || bad "target"
[ ! -e .orch/ci-run-1 ] && ok "répertoire d'exécution supprimé en sortie" || bad "ci-run résiduel"
# target-ci et répertoire d'exécution vidés AU DÉMARRAGE : un résidu d'une exécution tuée ne survit pas
mkdir -p target-ci/pr1/evil .orch/ci-run-1/vendor/evil
mv "$T/bin/bwrap" "$T/bwrap.orig"
cat >"$T/bin/bwrap" <<FAKE
#!/bin/sh
[ -e "$T/repo/target-ci/pr1/evil" ] && echo RESIDU >>"$T/residu"; [ -e "$T/repo/.orch/ci-run-1/vendor/evil" ] && echo RESIDU >>"$T/residu"
exec "$T/bwrap.orig" "\$@"
FAKE
chmod +x "$T/bin/bwrap"; rm -f "$T/residu"
run ok 1
mv "$T/bwrap.orig" "$T/bin/bwrap"
[ "$RC" = 0 ] && [ ! -e "$T/residu" ] && ok "target-ci et vendor vidés au démarrage (résidu d'une exécution tuée)" || bad "résidu au démarrage rc=$RC"
mkdir -p target-ci/pr1/evil; rm -f "$T/residu"
[ -e target-ci/pr1/evil ] && ok "contrôle : le résidu existait bien avant l'exécution" || bad "contrôle résidu"
rm -rf target-ci/pr1

# --- L1 : descripteurs hérités --------------------------------------------------------------------------
: >"$T/gh.log"; : >"$T/bwrap.log"; : >"$T/bwrap.fds"; echo ok >"$T/fetch.mode"
FETCH_MODE=ok bash scripts/internal-ci.sh 1 7>"$T/fd7" 13<"$T/fd7" >"$T/out" 2>&1; RC=$?
# 255 est le descripteur du script bwrap factice lui-même (bash lit son script par lui) : seul admis au-delà de 2.
[ "$RC" = 0 ] && [ -s "$T/bwrap.fds" ] && ! grep -vxE '[012]|255|.*/bin/bwrap' "$T/bwrap.fds" | grep -q . \
  && ok "aucun descripteur > 2 n'entre dans bwrap (7 et 13 hérités, verrous)" || bad "fds : $(tr '\n' ' ' <"$T/bwrap.fds")"

# --- L3 : extrait assaini -------------------------------------------------------------------------------
GATE_MODE=evil run ok 1
[ "$RC" = 1 ] && [ -f "$T/comment.md" ] && grep -q 'piège' "$T/comment.md" && grep -q 'rouge' "$T/comment.md" \
  && ! LC_ALL=C grep -q $'[\x01-\x08\x0b-\x1f\x7f]' "$T/comment.md" && ! grep -q $'\u202e\|\u202c\|\u200b' "$T/comment.md" \
  && ok "extrait : contrôle ANSI, bidi et largeur nulle retirés, texte et accents gardés" || bad "extrait : $(cat -v "$T/comment.md" 2>/dev/null | tail -5)"

# --- réessais réseau et statuts -------------------------------------------------------------------------
run net
[ "$RC" = 3 ] && ok "network failure exits 3" || bad "exit $RC"
[ "$(wc -l <"$T/fetch.count")" = 4 ] && ok "4 fetch attempts" || bad "attempts $(wc -l <"$T/fetch.count")"
grep -q 'state=error' "$T/gh.log" && grep -q 'description=infrastructure' "$T/gh.log" && ok "status error, 'infrastructure:' description" || bad "status"
! grep -q 'state=failure' "$T/gh.log" && ok "no failure status" || bad "failure posted"
run flaky
[ "$(wc -l <"$T/fetch.count")" = 3 ] && ok "flaky fetch recovers on attempt 3" || bad "flaky attempts"
! grep -q 'state=error' "$T/gh.log" && ok "no error status when retry succeeds" || bad "error posted"
run lock
[ "$(wc -l <"$T/fetch.count")" = 1 ] && ok "non-network fetch failure is not retried" || bad "lock retried"
grep -q 'state=failure' "$T/gh.log" && [ "$RC" = 1 ] && ok "lockfile failure stays failure, exit 1" || bad "lock verdict rc=$RC"

# Le statut publié porte l'hôte et le SHA-256 du journal ; le journal est celui qu'on retrouve sur disque.
run ok
desc="$(grep -o 'description=.*' "$T/gh.log" | tail -1)"
logf="$(ls .orch/ci-logs/pr1-*.log)"; lsha="$(sha256sum <"$logf" | cut -d' ' -f1)"
[[ "$desc" == *"sha256=$lsha"* && "$desc" == *"hôte=$(hostname -s | cut -c1-20)"* ]] && ok "description du statut : hôte + SHA-256 du journal" || bad "description: $desc"
grep -q 'state=success' "$T/gh.log" && [ "$RC" = 0 ] && ok "PR verte : statut success, sortie 0" || bad "success rc=$RC"
grep -q 'pr comment 1' "$T/gh.log" && ok "commentaire de PR publié" || bad "pas de commentaire"
grep -q "Fetch : crates.io par URL fixe" "$T/comment.md" && ok "le commentaire décrit le fetch de confiance" || bad "commentaire fetch"
! grep -q clerk "$T/bwrap.log" && ok "sans regles/ : pas de clerk test" || bad "clerk lancé à tort"

# --- M1 : chaîne Catala en liste blanche ----------------------------------------------------------------
# fichiers .catala_fr sans chaîne = ÉCHEC, jamais un passage silencieux
run ok 2
[ "$RC" = 1 ] && grep -q 'state=failure' "$T/gh.log" && grep -q 'chaîne Catala absente' "$T/out" "$(ls .orch/ci-logs/pr2-*.log)" && ok ".catala_fr sans CATALA_TOOLCHAIN : échec" || bad "catala absent rc=$RC"
PFX="$T/xdg/libre-paie/catala"; mkdir -p "$PFX"
mkclerk() { mkdir -p "$1/default/bin"; printf '#!/bin/sh\n' >"$1/default/bin/clerk"; chmod +x "$1/default/bin/clerk"; }
mkclerk "$PFX/v1"; mkclerk "$T/hors"
# faux HOME contenant le préfixe : $HOME entier et ses ancêtres doivent être refusés même s'ils ont un clerk
FH="$T/home"; mkdir -p "$FH/.ssh"; echo secret >"$FH/.ssh/id_ed25519"; mkclerk "$FH"
mkdir -p "$PFX/piege/.ssh"; mkclerk "$PFX/piege"
ln -s "$FH" "$PFX/lien-home"; ln -s "$T/hors" "$PFX/lien-hors"
for p in /nonexistent "$T/hors" "$FH" "$PFX" "$PFX/lien-home" "$PFX/lien-hors" "$PFX/piege" "$PFX/../catala/../catala" "$T/repo" "$HOME" /; do
  HOME="$FH" CATALA_TOOLCHAIN="$p" run ok 2
  [ "$RC" = 1 ] && ! grep -q 'clerk test' "$T/bwrap.log" && ok "CATALA_TOOLCHAIN=${p/#$T/\$T} refusé, jamais monté" || bad "toolchain $p rc=$RC"
done
# le préfixe lui-même déclaré au moyen d'un HOME lien symbolique : la comparaison porte sur les chemins résolus
ln -s "$FH" "$T/home-lien"; mkdir -p "$FH/.local/share/libre-paie/catala"
HOME="$T/home-lien" XDG_DATA_HOME="" CATALA_TOOLCHAIN="$T/home-lien" run ok 2
[ "$RC" = 1 ] && ! grep -q 'clerk test' "$T/bwrap.log" && ok "HOME lien symbolique : HOME entier refusé" || bad "home lien rc=$RC"
# préfixe qui est lui-même un lien symbolique (ici vers un dossier voisin qui contient une chaîne valide) : refusé
mkdir -p "$T/xdg-lien-cible/libre-paie/catala"; mkclerk "$T/xdg-lien-cible/libre-paie/catala/v1"; ln -s "$T/xdg-lien-cible" "$T/xdg-lien"
XDG_DATA_HOME="$T/xdg-lien" CATALA_TOOLCHAIN="$T/xdg-lien/libre-paie/catala/v1" run ok 2
[ "$RC" = 1 ] && ! grep -q 'clerk test' "$T/bwrap.log" && grep -q 'lien symbolique' "$T/out" "$(ls .orch/ci-logs/pr2-*.log)" && ok "préfixe Catala lui-même lien symbolique : refusé" || bad "préfixe lien rc=$RC"
XDG_DATA_HOME="$T/xdg-lien-cible" CATALA_TOOLCHAIN="$T/xdg-lien-cible/libre-paie/catala/v1" run ok 2
[ "$RC" = 0 ] && ok "contrôle positif : le même préfixe sans lien est accepté" || bad "préfixe sans lien rc=$RC"
CATALA_TOOLCHAIN="$PFX/v1" run ok 2
[ "$RC" = 0 ] && grep -q -- "--ro-bind $PFX/v1 $PFX/v1" "$T/bwrap.log" && grep -q -- "clerk test" "$T/bwrap.log" && ok "contrôle positif : chaîne sous le préfixe, montée en lecture seule, clerk test lancé" || bad "toolchain ok rc=$RC $(tail -3 "$T/out")"
grep -q -- "--bind $PFX" "$T/bwrap.log" && bad "chaîne montée en écriture" || ok "la chaîne n'est jamais montée en écriture"
# `just ci` (recette `arrondis`) reçoit la chaîne en lecture seule et CATALA_TOOLCHAIN / CATALA_SWITCH
grep -- "just ci" "$T/bwrap.log" | grep -q -- "--ro-bind $PFX/v1 $PFX/v1" && grep -- "just ci" "$T/bwrap.log" | grep -q -- "--setenv CATALA_TOOLCHAIN $PFX/v1 --setenv CATALA_SWITCH default" \
  && ok "just ci reçoit la chaîne Catala (CATALA_TOOLCHAIN, CATALA_SWITCH) en lecture seule" || bad "just ci sans chaîne Catala"
# répertoire regles/ sans .catala_fr et sans chaîne : signalé « non lancé », pas d'échec
run ok 3
[ "$RC" = 0 ] && grep -q 'non lancé' "$T/comment.md" && ! grep -q 'clerk test' "$T/bwrap.log" && ok "regles/ vide : clerk signalé (non lancé), pas d'échec" || bad "regles vide rc=$RC"

# --dry-run : ne publie rien, n'exécute rien
: >"$T/gh.log"; : >"$T/bwrap.log"; out="$(bash scripts/internal-ci.sh 2 --dry-run 2>&1)"; rc=$?
[ $rc = 0 ] && [[ "$out" == *"clerk test"* && "$out" == *"ABSENTE"* ]] && ! grep -q "statuses\|pr comment" "$T/gh.log" && [ ! -s "$T/bwrap.log" ] && ok "--dry-run : plan affiché, rien publié, rien exécuté" || bad "dry-run: $out"
GH_ASSOC=NONE run ok 2 --dry-run
[ "$RC" = 5 ] && ok "--dry-run d'une PR non autorisée : refus (5)" || bad "dry-run refus rc=$RC"
# l'argument inconnu et le numéro non numérique sont refusés
bash scripts/internal-ci.sh 1 --full >/dev/null 2>&1; [ $? = 2 ] && ok "argument inconnu refusé" || bad "arg inconnu"
bash scripts/internal-ci.sh '1; rm -rf /' >/dev/null 2>&1; [ $? = 2 ] && ok "numéro de PR non numérique refusé" || bad "pr non numérique"
bash scripts/internal-ci.sh --nightly --sha "$SHA" >/dev/null 2>&1; [ $? = 2 ] && ok "--sha refusé avec --nightly" || bad "nightly sha"
# rust-toolchain.toml : chemin de toolchain refusé
run ok 4
[ "$RC" = 2 ] && grep -q 'rust-toolchain.toml' "$T/gh.log" && ok "toolchain à chemin refusée avant toute exécution" || bad "toolchain evil rc=$RC"
! grep -q . "$T/bwrap.log" && ok "aucun bac à sable lancé pour une toolchain invalide" || bad "bwrap lancé"

# verrou par PR : une seconde exécution sur la même PR sort en erreur d'infrastructure sans rien lancer
mkdir -p .orch; : >"$T/fetch.count"
( echo net >"$T/fetch.mode"; exec 5>.orch/pr1.lock; flock 5; FETCH_MODE=net bash scripts/internal-ci.sh 1 >"$T/out" 2>&1; echo $? >"$T/lock.rc" )
[ "$(cat "$T/lock.rc")" = 3 ] && grep -q 'une autre exécution de internal-ci est active pour la PR 1' "$T/out" && [ ! -s "$T/fetch.count" ] \
  && ok "second run on the same PR exits 3 without running" || bad "per-PR lock rc=$(cat "$T/lock.rc")"
( echo net >"$T/fetch.mode"; exec 5>.orch/pr1.lock; flock 5; FETCH_MODE=net bash scripts/internal-ci.sh 2 >"$T/out" 2>&1 ); grep -q 'une autre exécution de internal-ci' "$T/out" && bad "lock leaks across PRs" || ok "lock is per PR"

# gh réessayé : l'appel échoue deux fois, puis réussit
cat >"$T/bin/gh" <<FAKE
#!/bin/sh
echo "\$*" >>"$T/gh.calls"
[ "\$(wc -l <"$T/gh.calls")" -ge 3 ] && exit 0; echo "dial tcp: lookup api.github.com: no such host" >&2; exit 1
FAKE
source scripts/lib/ci-retry.sh; : >"$T/gh.calls"
retry "$T/bin/gh" api x >/dev/null 2>&1 && [ "$(wc -l <"$T/gh.calls")" = 3 ] && ok "gh call retried until success" || bad "gh retry"
CI_RETRY_DELAYS="0 0" retry false 2>/dev/null; [ $? = 1 ] && ok "retry is bounded and returns last rc" || bad "bounded"
exit $fail
