#!/usr/bin/env bash
# Chapitre V.10 : gRPC avec tonic et prost.
#   ./demo.sh
# Compile le contrat proto (avec protox, sans protoc), affiche un message
# protobuf octet par octet face au JSON, lance le serveur de stock et un client
# reliés en HTTP/2 local (appels unaires, statuts, délai, flux), puis fait évoluer
# un message. Nécessite cargo.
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
    (cd "$exemples/grpc" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p grpc --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p grpc)

echo
echo "== 1. le contrat et le format binaire"
lance fil

echo
echo "== 2. appels unaires et flux"
lance scenario

echo
echo "== 3. faire évoluer le contrat"
lance evolution
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/contrat/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/appels/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/evolution/resultats.txt"
