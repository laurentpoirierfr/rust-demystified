#!/usr/bin/env bash
# Chapitre II.6 : structures, énumérations et filtrage par motif.
#   ./demo.sh
# Lance les programmes de exemples/enumerations (états de commande, tailles,
# filtrage), ses tests, et fait compiler les programmes refusés de
# exemples/enumerations/refus. Nécessite Rust (cargo, rustc).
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
    (cd "$exemples/enumerations" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    echo "-- cargo run --bin $1"
    (cd "$exemples" && cargo run --locked -q -p enumerations --bin "$1" 2>&1)
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p enumerations)

echo
echo "== 1. les structures"
refus melange

echo
echo "== 2. les énumérations : l'état d'une commande"
lance etats
refus etat_impossible
lance tailles
echo "-- cargo test"
(cd "$exemples" && cargo test --locked -q -p enumerations 2>&1) | grep -E '^test result: ok. [1-9]'

echo
echo "== 3. le filtrage par motif"
lance filtrage
refus nouvel_etat
} > "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/structures/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/etats/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/filtrage/resultats.txt"
