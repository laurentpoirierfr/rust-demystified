#!/usr/bin/env bash
# Chapitre II.10 : closures et itérateurs.
#   ./demo.sh
# Lance les programmes de exemples/iterateurs (fermetures, paresse des
# itérateurs, chiffre d'affaires par catégorie, boucle contre itérateurs mesurés),
# fait compiler les programmes de exemples/iterateurs/refus, puis compare le code
# assembleur de la boucle et de la chaîne d'itérateurs (asm.py).
# Nécessite Rust (cargo, rustc) et Python 3.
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
    (cd "$exemples/iterateurs" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p iterateurs --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p iterateurs)

echo
echo "== 1. les fermetures"
lance fermetures
refus fn_once

echo
echo "== 2. des itérateurs paresseux"
lance paresse
refus paresseux

echo
echo "== 3. boucle ou itérateurs : le coût"
lance cout
lance cout
lance cout
echo "-- cargo rustc --release --lib -- --emit asm"; (cd "$exemples" && cargo rustc --locked -q --release -p iterateurs --lib -- --emit asm); python3 "$exemples/iterateurs/asm.py" "$(find "$CARGO_TARGET_DIR/release" -name 'iterateurs-*.s' | head -1)"
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/fermetures/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/paresse/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/cout/resultats.txt"
