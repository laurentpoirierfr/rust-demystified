#!/usr/bin/env bash
# Résume la sortie de cargo clippy, lue sur l'entrée standard :
# une ligne par avertissement, avec sa position, le nom du lint et le message.
#   cargo clippy … 2>&1 | lints.sh
set -euo pipefail
awk '
/^warning: / && !/generated [0-9]+ warning/ { msg = substr($0, 10); pos = ""; next }
/^ *--> / && pos == "" { pos = $2; sub(/^.*\//, "", pos) }
/#[a-z_]+$/ && msg != "" {
    lint = $0; sub(/^.*#/, "", lint)
    printf "   %-22s %-24s %s\n", pos, lint, msg
    n++; msg = ""
}
END { printf "   %d avertissement(s)\n", n }
'
