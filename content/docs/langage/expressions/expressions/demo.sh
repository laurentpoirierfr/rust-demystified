#!/usr/bin/env bash
# Chapitre II.2 : expressions et contrôle de flux.
#   ./demo.sh
# Lance les programmes de exemples/expressions (frais de port, paiement
# réessayé, entrepôts), ses tests, et fait compiler les programmes refusés de
# exemples/expressions/refus. Nécessite Rust (cargo, rustc).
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
    (cd "$exemples/expressions" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    echo "-- cargo run --bin $1"
    (cd "$exemples" && cargo run --locked -q -p expressions --bin "$1" 2>&1)
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p expressions)

echo
echo "== 1. tout est expression"
refus branches
refus point_virgule

echo
echo "== 2. match : les frais de port"
lance frais
refus exhaustif
echo "-- cargo test"
(cd "$exemples" && cargo test --locked -q -p expressions 2>&1) | grep -E '^test result: ok. [1-9]'

echo
echo "== 3. les boucles"
lance paiement
lance entrepots
} > "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/expressions/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/filtrage/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/boucles/resultats.txt"
