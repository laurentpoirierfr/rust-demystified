#!/usr/bin/env bash
# Chapitre III.3 : le temps.
#   ./demo.sh
# Lance les programmes de exemples/temps (Instant, SystemTime et Duration ;
# date de livraison en jours ouvrés avec jiff ; fuseaux et changements d'heure),
# et fait compiler les programmes de exemples/temps/refus.
# Nécessite Rust (cargo, rustc) et la base des fuseaux du système (tzdata).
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
    (cd "$exemples/temps" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p temps --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q --release -p temps)

echo
echo "== 1. deux horloges"
lance horloges
refus instant_entier
refus instant_systemtime

echo
echo "== 2. la date de livraison"
lance livraison

echo
echo "== 3. fuseaux et heure d'été"
lance fuseaux
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/horloges/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/livraison/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/fuseaux/resultats.txt"
