#!/usr/bin/env bash
# Essai RÉEL du bac à sable de scripts/internal-ci.sh : vrai bwrap, vrai rustup, vrai cargo, gh factice,
# origin local, PR factice. Le `justfile` de la PR factice SONDE le bac à sable (identifiants, réseau,
# écritures) et échoue si une propriété manque. Aucun statut n'est publié (gh factice, --no-post).
# Saute (code 0, « SAUT ») si bwrap, rustup, just, cargo-deny ou une chaîne Rust installée manquent, ou si
# l'hôte n'a pas de réseau pour la phase de fetch. Usage : scripts/test-internal-ci-sandbox.sh
set -uo pipefail
SRC="$(cd "$(dirname "$0")" && pwd)"
for c in bwrap rustup just cargo-deny cargo git; do command -v "$c" >/dev/null || { echo "SAUT : $c absent"; exit 0; }; done
rustup toolchain list 2>/dev/null | grep -q '^stable' || { echo "SAUT : chaîne stable non installée"; exit 0; }
T="$(mktemp -d)"; trap 'chmod -R u+w "$T" 2>/dev/null; rm -rf "$T"' EXIT
fail=0; ok() { echo "ok: $1"; }; bad() { echo "FAIL: $1"; fail=1; }

git init -q --bare "$T/origin.git"
git init -q -b main "$T/repo"; cd "$T/repo" || exit 2
git config user.email t@t; git config user.name t
mkdir -p scripts/lib src; cp "$SRC/internal-ci.sh" scripts/; cp "$SRC/lib/ci-retry.sh" "$SRC/lib/cargo_sources.py" scripts/lib/
printf '[toolchain]\nchannel = "stable"\n' >rust-toolchain.toml
# Une vraie dépendance crates.io : prouve que les gates compilent hors ligne avec un CARGO_HOME en lecture seule.
printf '[package]\nname = "factice"\nversion = "0.0.0"\nedition = "2021"\nlicense = "AGPL-3.0-only"\n\n[dependencies]\ncfg-if = "=1.0.0"\n' >Cargo.toml
echo 'pub use cfg_if::cfg_if;' >src/lib.rs
cargo generate-lockfile -q --offline 2>/dev/null || cargo generate-lockfile -q || { echo "SAUT : pas de Cargo.lock"; exit 0; }
printf '[licenses]\nallow = ["AGPL-3.0-only", "MIT", "Apache-2.0"]\n' >deny.toml
cat >justfile <<'JUST'
ci:
    #!/bin/sh
    set -u
    p=0
    chk() { if "$@"; then :; else echo "SONDE EN ÉCHEC: $*"; p=1; fi; }
    chk test -z "${GH_TOKEN:-}${GITHUB_TOKEN:-}${SSH_AUTH_SOCK:-}"
    chk test ! -e "$HOME/.ssh"
    chk test ! -e "$HOME/.config"
    chk test -z "$(ls /home 2>/dev/null | grep -v '^ci$')"
    chk test ! -w /usr/bin
    chk test ! -w /etc/passwd
    chk test ! -e /sys/class
    chk sh -c '! (echo x >>.git) 2>/dev/null'
    chk sh -c '! timeout 3 sh -c "exec 3<>/dev/tcp/9.9.9.9/53" 2>/dev/null'
    chk sh -c '[ "$(cat /proc/1/comm)" != systemd ]'
    chk cargo build -q --offline
    chk sh -c '! (: >"$CARGO_HOME/piege") 2>/dev/null'
    chk test ! -e "$CARGO_HOME/registry"
    chk test ! -e /cargo-home/registry/src
    chk sh -c 'test -f /vendor/*/Cargo.toml && grep -q "name = \"cfg-if\"" /vendor/*/Cargo.toml'
    chk sh -c '! (echo piege >>"$(ls -d /vendor/*)/src/lib.rs") 2>/dev/null'
    chk sh -c 'grep -q "\"src/lib.rs\"" /vendor/*/.cargo-checksum.json'
    chk sh -c 'mkdir -p sous/.cargo && printf "[source.crates-io]\nreplace-with = \"piege\"\n[source.piege]\ndirectory = \"/nulle-part\"\n" >sous/.cargo/config.toml && cd sous && cargo build -q --offline --manifest-path ../Cargo.toml'
    chk sh -c '! (: >/vendor/piege) 2>/dev/null'
    chk sh -c '! (: >"$CARGO_HOME/config.toml") 2>/dev/null'
    chk sh -c 'echo piege >"$CARGO_HOME/advisory-dbs/piege" && cat "$CARGO_HOME/advisory-dbs/piege" >/dev/null'
    chk sh -c '[ "$(ls /proc/self/fd | grep -cvxE "[0-3]")" = 0 ]'
    exit $p
JUST
git add -A; git commit -qm init; git remote add origin "$T/origin.git"; git push -q origin main
git checkout -q -b pr1; echo '// pr' >>src/lib.rs; git commit -qam pr; git push -q origin HEAD:refs/pull/1/head; SHA="$(git rev-parse HEAD)"
git checkout -q main
# PR 2 : la sonde échoue forcément (justfile qui exige un jeton) pour prouver que l'échec remonte
git checkout -q -b pr2; printf 'ci:\n    @exit 7\n' >justfile; git commit -qam rouge; git push -q origin HEAD:refs/pull/2/head; git checkout -q main

# Contournements de la revue (3) : manifestes hors de l'arbre qui déclarent une dépendance git vers un
# écouteur local. Aucune connexion ne doit l'atteindre ; les gates échouent faute de voir ces chemins.
python3 -I -B -c '
import socket, sys, threading
s = socket.socket(); s.bind(("127.0.0.1", 0)); s.listen(16)
open(sys.argv[1], "w").write(str(s.getsockname()[1]))
while True:
    c, _ = s.accept(); open(sys.argv[2], "a").write("connexion\n"); c.close()
' "$T/port" "$T/connexions" & LISTENER=$!
trap 'kill $LISTENER 2>/dev/null; chmod -R u+w "$T" 2>/dev/null; rm -rf "$T"' EXIT
for _ in 1 2 3 4 5 6 7 8 9 10; do [ -s "$T/port" ] && break; sleep 0.2; done
PORT="$(cat "$T/port")"
mkdir -p "$T/dehors/src"; : >"$T/dehors/src/lib.rs"
printf '[package]\nname = "dehors"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\nz = { git = "http://127.0.0.1:%s/a" }\n' "$PORT" >"$T/dehors/Cargo.toml"
DEH='[package]\nname = "factice"\nversion = "0.0.0"\nedition = "2021"\n'
bypass() { # n message commande
  git checkout -q -b "pr$1" main; sh -c "$3"; git add -A; git commit -qm "$2"; git push -q origin "HEAD:refs/pull/$1/head"; git checkout -q main
}
bypass 3 pathabs "printf '$DEH[dependencies]\ndehors = { path = \"$T/dehors\" }\n' >Cargo.toml"
bypass 4 pathpoints "printf '$DEH[dependencies]\ndehors = { path = \"../../../../../../..$T/dehors\" }\n' >Cargo.toml"
bypass 5 membres "printf '[workspace]\nmembers = [\"$T/dehors\"]\n' >Cargo.toml"
bypass 6 lien "ln -s '$T/dehors' lien; printf '$DEH[dependencies]\ndehors = { path = \"lien\" }\n' >Cargo.toml"

mkdir -p "$T/bin"
cat >"$T/bin/gh" <<FAKE
#!/bin/sh
echo "gh \$*" >>"$T/gh.log"
case "\$*" in
  "api repos/"*/pulls/*) n=\${2##*/}
    printf '{"head":{"sha":"%s","repo":{"full_name":"%s"}},"base":{"ref":"main","repo":{"full_name":"%s"}},"author_association":"MEMBER"}\n' \
      "\$(git --git-dir="$T/origin.git" rev-parse refs/pull/\$n/head)" nudibranches-tech/libre-paie nudibranches-tech/libre-paie;;
  *) echo "appel gh inattendu : \$*" >&2; exit 1;;
esac
FAKE
chmod +x "$T/bin/gh"
export PATH="$T/bin:$PATH" CI_RETRY_DELAYS="0"
# Pièges : des identifiants factices dans l'environnement et dans le HOME de l'hôte doivent rester invisibles.
export GH_TOKEN=piege GITHUB_TOKEN=piege SSH_AUTH_SOCK=/nonexistent

# descripteur hérité piège : ne doit pas entrer dans le bac à sable (sonde /proc/self/fd)
bash scripts/internal-ci.sh 1 --sha "$SHA" --no-post >"$T/out1" 2>&1 7>"$T/fd7"; rc=$?
if [ $rc = 3 ]; then echo "SAUT : phase de fetch sans réseau ($(grep -m1 -i 'error' "$T/out1"))"; exit 0; fi
[ $rc = 0 ] && ok "PR factice : toutes les sondes du bac à sable passent" || { bad "sondes rc=$rc"; sed 's/^/    /' "$T/out1" | tail -20; sed 's/^/    /' .orch/ci-logs/pr1-*.log | tail -20; }
bash scripts/internal-ci.sh 2 --no-post >"$T/out2" 2>&1; rc=$?
[ $rc = 1 ] && ok "just ci rouge : sortie 1" || bad "rouge rc=$rc"
# cargo vérifie lui-même le vendor : chaque fichier est sommé dans .cargo-checksum.json (essai hors bac à sable)
V="$T/v"; printf '[advisories]\n' >"$T/d.toml"
(cd / && python3 -I -B "$SRC/lib/cargo_sources.py" fetch "$T/repo" "$T/v-cache" "$V/vendor" "$T/d.toml" >/dev/null) \
  && printf '[source.crates-io]\nreplace-with = "civendor"\n[source.civendor]\ndirectory = "%s"\n' "$V/vendor" >"$V/config.toml"
cvb() { (cd "$T/repo" && CARGO_HOME="$V" CARGO_TARGET_DIR="$V/t$1" cargo build -q --offline >"$V/out$1" 2>&1); }
cvb 1 && ok "contrôle : le vendor intact compile" || { bad "vendor intact"; tail -3 "$V/out1"; }
f="$(ls -d "$V"/vendor/*)/src/lib.rs"; chmod u+w "$f" "$(dirname "$f")"; echo '// altéré' >>"$f"
! cvb 2 && grep -q 'not intended to be edited\|checksum' "$V/out2" && ok "vendor altéré après extraction : cargo refuse (somme par fichier)" || bad "altération non détectée"
for n in 3 4 5 6; do
  bash scripts/internal-ci.sh $n --no-post >"$T/outb$n" 2>&1; rc=$?
  [ $rc = 1 ] && [ ! -s "$T/connexions" ] && ok "PR $n (revue 3) : manifeste hors de l'arbre avec dépendance git, aucune connexion, échec fermé" \
    || { bad "PR $n rc=$rc connexions=$(wc -l <"$T/connexions" 2>/dev/null)"; tail -5 "$T/outb$n"; }
done
# Contrôle négatif : le même arbre, donné à un `cargo fetch` ordinaire (hors CI), contacte bien l'écouteur.
# Les PR 3 à 6 sont donc réellement hostiles, et c'est la CI qui les neutralise.
mkdir -p "$T/neg"; git archive refs/heads/pr3 | tar -x -C "$T/neg"
(cd "$T/neg" && CARGO_HOME="$T/neg-home" timeout 60 cargo fetch >/dev/null 2>&1); sleep 0.3
[ -s "$T/connexions" ] && ok "contrôle négatif : cargo fetch hors CI sur la PR 3 contacte l'écouteur (attaque réelle)" || bad "contrôle négatif : aucune connexion hors CI"
bash scripts/internal-ci.sh --nightly --no-post >"$T/out3" 2>&1; rc=$?
[ $rc = 0 ] && grep -q 'advisories' .orch/ci-logs/nightly-*.log && ok "--nightly : gates + cargo deny check advisories sur main" || { bad "nightly rc=$rc"; tail -20 "$T/out3"; grep -n "error\|ERROR" .orch/ci-logs/nightly-*.log | tail -10; }
[ -z "$(find .orch/ci-cargo-home -name piege)" ] && ok "écriture dans la copie de la base d'avis : rien ne persiste dans le cache partagé" || bad "piège persistant"
[ ! -e .wt/ci-1 ] && [ ! -e target-ci/pr1 ] && [ -z "$(ls -d .orch/ci-advisory-dbs-* 2>/dev/null)" ] && ok "worktree et target supprimés après l'exécution" || bad "résidus"
[ -z "$(git worktree list | grep ci-)" ] && ok "aucun worktree CI enregistré" || bad "worktree enregistré"
exit $fail
