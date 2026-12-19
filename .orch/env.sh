# Environnement des agents et de la CI interne : `source .orch/env.sh` avant cargo.
# Un agent concurrent définit son propre CARGO_TARGET_DIR (ex. target-<id>) avant de sourcer.
export CARGO_INCREMENTAL=0
racine="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$racine/target}"
unset racine
