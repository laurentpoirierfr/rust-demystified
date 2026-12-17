#!/usr/bin/env bash
# Chapitre II.8 : les traits.
#   ./demo.sh
# Lance les programmes de exemples/traits (paiement en plusieurs moyens, coût
# des appels générique, dyn et énumération sur 10 millions de moyens, traits
# standard) en release, et fait compiler les programmes de exemples/traits/refus.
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
    (cd "$exemples/traits" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p traits --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p traits)

echo
echo "== 1. définir et implémenter"
lance paiement
refus methode_manquante
refus orphelin

echo
echo "== 2. dyn ou générique"
lance appels
lance appels
refus non_dyn

echo
echo "== 3. les traits de la bibliothèque standard"
lance standard
refus flottant_eq
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/definir/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/dynamique/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/standard/resultats.txt"
