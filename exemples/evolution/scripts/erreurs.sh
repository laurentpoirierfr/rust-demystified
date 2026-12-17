#!/usr/bin/env bash
# Pour chaque compilateur, ce qui manque à un témoin : les noms absents
# (E0599, E0432, E0433) et les fonctionnalités encore instables (E0658).
#   erreurs.sh temoins/nouveautes.rs 1.85.0 1.86.0 … stable
set -euo pipefail
cd "$(dirname "$0")/.."
temoin=$1; shift
sortie=$(mktemp -d); trap 'rm -rf "$sortie"' EXIT
echo "-- rustc +<version> --edition 2024 $temoin : ce qui manque"
for v in "$@"; do
    messages=$( (rustc +"$v" --color never --edition 2024 "$temoin" -o "$sortie/prog" 2>&1 || true) | grep -E '^error' || true)
    absents=$(echo "$messages" | grep -E '^error\[E0(599|432|433)\]' \
        | grep -oE '(named|find|import) `[^`]+`' | sed -E 's/.*`([^`]+)`/\1/' | sort -u | paste -sd ' ' - || true)
    instables=$(echo "$messages" | grep -E '^error\[E0658\]' \
        | grep -oE 'feature `[^`]+`' | sed -E 's/.*`([^`]+)`/\1/' | sort -u | paste -sd ' ' - || true)
    printf '   %-8s absents : %-50s instables : %s\n' \
        "$(rustc +"$v" -vV | sed -n 's/^release: //p')" "${absents:--}" "${instables:--}"
done
