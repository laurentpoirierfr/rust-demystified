#!/usr/bin/env bash
# Chapitre III.4 : la sérialisation.
#   ./demo.sh
# Lance les programmes de exemples/serialisation (la commande en JSON et les
# erreurs de lecture, les quatre représentations d'une énumération, des montants
# exacts, 100 000 commandes écrites et relues), et compile l'exemple refusé.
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
    (cd "$exemples/serialisation" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p serialisation --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p serialisation)

echo
echo "== 1. la commande en JSON"
lance json
echo "-- cargo build --features refus --example sans_derive"; (cd "$exemples" && cargo build --locked -q -p serialisation --features refus --example sans_derive 2>&1 | sed -n '1,16p') || true

echo
echo "== 2. les énumérations"
lance representations

echo
echo "== 3. montants exacts et débit"
lance montants
lance debit
lance debit
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/json/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/enumerations/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/montants/resultats.txt"
