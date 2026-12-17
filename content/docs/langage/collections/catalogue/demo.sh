#!/usr/bin/env bash
# Chapitre II.11 : collections et chaînes.
#   ./demo.sh
# Lance les programmes de exemples/collections (catalogue en HashMap, recherche
# par référence mesurée sur 100, 10 000 et 1 000 000 de produits, ordres de tri,
# chaînes et UTF-8) en release, et fait compiler les programmes de
# exemples/collections/refus. Nécessite Rust (cargo, rustc).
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
    (cd "$exemples/collections" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p collections --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p collections)

echo
echo "== 1. le catalogue dans une HashMap"
lance catalogue
lance recherche
lance recherche
refus cle_emprunt

echo
echo "== 2. les ordres de tri"
lance tris

echo
echo "== 3. String, &str et UTF-8"
lance chaines
refus index_chaine
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/catalogue/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/tris/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/chaines/resultats.txt"
