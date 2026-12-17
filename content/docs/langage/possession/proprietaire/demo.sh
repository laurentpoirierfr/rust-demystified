#!/usr/bin/env bash
# Chapitre II.3 : la possession.
#   ./demo.sh
# Lance les programmes de exemples/possession (compilés en release : la
# mesure du clonage en a besoin) et fait compiler les programmes refusés de
# exemples/possession/refus. Nécessite Rust (cargo, rustc).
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
    (cd "$exemples/possession" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    echo "-- cargo run --release --bin $1"
    (cd "$exemples" && cargo run --locked -q --release -p possession --bin "$1" 2>&1)
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p possession)

echo
echo "== 1. un seul propriétaire : le déplacement"
lance deplacement
refus apres_deplacement
refus boucle

echo
echo "== 2. Copy et Clone"
lance copie
refus copy_string

echo
echo "== 3. Drop"
lance reservation
} > "$sortie"

# Le numéro du fil d'exécution change à chaque panique.
sed -i "s#thread 'main' ([0-9]*)#thread 'main' (…)#" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/proprietaire/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/copie/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/liberation/resultats.txt"
