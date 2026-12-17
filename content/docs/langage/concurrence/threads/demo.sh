#!/usr/bin/env bash
# Chapitre II.13 : la concurrence.
#   ./demo.sh
# Lance les programmes de exemples/concurrence (threads et scope, le dernier
# moulin acheté par 8 clients, canaux, 8 millions de ventes comptées de quatre
# façons) en release, et fait compiler les programmes de exemples/concurrence/refus.
# Nécessite Rust (cargo, rustc).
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
    (cd "$exemples/concurrence" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p concurrence --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p concurrence)

echo
echo "== 1. lancer des threads"
lance threads
refus emprunt_thread

echo
echo "== 2. partager l'état : le dernier moulin"
refus arc_mutable
lance moulin

echo
echo "== 3. canaux et compteurs"
lance commandes
refus envoye
lance compteurs
lance compteurs
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/threads/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/partage/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/canaux/resultats.txt"
