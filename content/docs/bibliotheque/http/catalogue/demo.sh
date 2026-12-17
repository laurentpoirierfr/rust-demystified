#!/usr/bin/env bash
# Chapitre III.6 : HTTP.
#   ./demo.sh
# Lance les programmes de exemples/http-boutique : le catalogue exposé avec axum
# et interrogé avec reqwest ; le service de paiement simulé, appelé avec délai,
# nouvelles tentatives et clé d'idempotence ; le catalogue sous charge.
# Tout tourne sur 127.0.0.1, sur des ports libres. Nécessite Rust (cargo).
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
    (cd "$exemples/http-boutique" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p http-boutique --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p http-boutique)

echo
echo "== 1. le catalogue avec axum"
lance catalogue

echo
echo "== 2. appeler le paiement avec reqwest"
lance paiement

echo
echo "== 3. sous charge"
lance charge
lance charge
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/catalogue/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/paiement/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/charge/resultats.txt"
