#!/usr/bin/env bash
# Chapitre II.14 : la programmation asynchrone.
#   ./demo.sh
# Lance les programmes de exemples/asynchrone (futures paresseuses et exécuteur
# écrit à la main, mille e-mails de confirmation avec tokio, join! et select!,
# 10 000 attentes en threads ou en tâches) en release, et fait compiler les
# programmes de exemples/asynchrone/refus. Nécessite Rust (cargo, rustc) et Linux
# (la mémoire est lue dans /proc/self/status).
# La sortie est découpée en un resultats.txt par page du chapitre.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH" LC_ALL=C
page=$(cd "$(dirname "$0")/.." && pwd)
exemples=$(cd "$(dirname "$0")/../../../../../exemples" && pwd)
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
export CARGO_TARGET_DIR="$tmp/target"
sortie="$tmp/sortie.txt"

refus() {
    echo "-- rustc --edition 2024 refus/$1.rs"
    (cd "$exemples/asynchrone" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p asynchrone --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p asynchrone)

echo
echo "== 1. des futures paresseuses"
lance paresse
refus await_hors_async

echo
echo "== 2. mille e-mails : combiner les futures"
lance courriels

echo
echo "== 3. threads ou tâches"
lance charge threads
lance charge taches
lance charge threads
lance charge taches
refus garde_await
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/futures/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/combiner/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/threads-ou-taches/resultats.txt"
