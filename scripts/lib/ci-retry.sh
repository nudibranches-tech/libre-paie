# Aides de réessai pour scripts/internal-ci.sh. À sourcer, pas à exécuter.
# Le réseau de l'hôte coupe parfois les connexions : les appels réseau (gh, phase de fetch en bac à sable)
# sont réessayés avec un délai croissant et borné. Les étapes de test ne sont JAMAIS réessayées.
# CI_RETRY_DELAYS (secondes, séparées par des espaces) remplace le délai ; 4 essais = 3 délais par défaut.
CI_EXIT_INFRA=3   # code distinct : échec d'infrastructure, verdict inconnu (la file de fusion réessaie une fois)

ci_delays() { # affiche les délais, un par ligne
  local d; for d in ${CI_RETRY_DELAYS:-5 15 45}; do [[ "$d" =~ ^[0-9]+$ ]] && echo "$d"; done
}

retry() { # commande...   réessaie jusqu'au succès ou à l'épuisement des délais ; renvoie le dernier code
  local -a delays; mapfile -t delays < <(ci_delays)
  local i=0 rc
  while :; do
    "$@" && return 0
    rc=$?
    [ "$i" -lt "${#delays[@]}" ] || return "$rc"
    echo "retry: '$1' échec (rc=$rc), essai $((i+1))/$((${#delays[@]}+1)); attente ${delays[$i]} s" >&2
    sleep "${delays[$i]}"; i=$((i+1))
  done
}

# Cette sortie ressemble-t-elle à une panne réseau ou d'infrastructure passagère (et non à une vraie
# erreur de `--locked`, de configuration deny, etc.) ? Seules celles-là sont réessayées et signalées `error`.
ci_infra_text() { # file
  grep -qiE 'could not resolve|failed to resolve|resolve host|name or service|temporary failure|connection (reset|refused|timed out|closed)|timed out|spurious network|ssl (connect )?error|ssl_error|tls handshake|early eof|rpc failed|curl: \([0-9]+\)|unable to connect|failed to connect|broken pipe|unexpected disconnect|remote end hung up|failed to download|unable to update|failed to fetch|Could not read from remote' "$1"
}

# ci_fetch_step <name> <command...>   (utilise les globales LOG, RESULTS, FAIL)
# Lance la commande de fetch avec la politique de réessai. Chaque essai est ajouté à $LOG.
#   succès                          -> ajoute une ligne « pass », renvoie 0
#   échec hors réseau               -> ajoute une ligne FAIL, met FAIL=1, renvoie 0 (pas de réessai)
#   échec réseau, réessais épuisés  -> ajoute une ligne infra, renvoie $CI_EXIT_INFRA (l'appelant publie `error`)
ci_fetch_step() {
  local name="$1"; shift
  local -a delays; mapfile -t delays < <(ci_delays)
  local t0=$SECONDS i=0 att rc
  att="$(mktemp)" || return 1
  while :; do
    echo "=== $name (essai $((i+1))/$((${#delays[@]}+1))): $*" >>"$LOG"
    # Par un tube, pas par le descripteur du journal : le bac à sable ne doit pas pouvoir tronquer le journal.
    "$@" 2>&1 </dev/null | cat >"$att"; rc=${PIPESTATUS[0]}
    cat "$att" >>"$LOG"
    if [ "$rc" = 0 ]; then
      RESULTS+=("| \`$name\` | ✅ pass | $((SECONDS-t0)) s |"); rm -f "$att"; return 0
    fi
    if ! ci_infra_text "$att"; then
      RESULTS+=("| \`$name\` | ❌ FAIL | $((SECONDS-t0)) s |"); FAIL=1; rm -f "$att"; return 0
    fi
    if [ "$i" -ge "${#delays[@]}" ]; then
      RESULTS+=("| \`$name\` | ⚠️ erreur d'infrastructure (réseau) après $((i+1)) essais | $((SECONDS-t0)) s |")
      rm -f "$att"; return "$CI_EXIT_INFRA"
    fi
    echo "--- panne réseau passagère (rc=$rc) ; attente ${delays[$i]} s" >>"$LOG"
    sleep "${delays[$i]}"; i=$((i+1))
  done
}
