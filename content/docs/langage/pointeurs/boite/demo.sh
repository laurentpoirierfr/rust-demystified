#!/usr/bin/env bash
# Chapitre II.12 : les pointeurs intelligents.
#   ./demo.sh
# Lance les programmes de exemples/pointeurs (règles de promotion récursives
# en Box, produit partagé en Rc<RefCell>, arbre de catégories qui fuit avec un
# parent Rc et non avec un parent Weak), et fait compiler les programmes de
# exemples/pointeurs/refus. Nécessite Rust (cargo, rustc).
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
    (cd "$exemples/pointeurs" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p pointeurs --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q --release -p pointeurs)

echo
echo "== 1. Box et les types récursifs"
lance boite
refus recursif

echo
echo "== 2. Rc et RefCell : partager et modifier"
lance partage
refus rc_mutable
refus rc_thread

echo
echo "== 3. les cycles et Weak"
lance cycles
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/boite/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/partage/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/cycles/resultats.txt"
