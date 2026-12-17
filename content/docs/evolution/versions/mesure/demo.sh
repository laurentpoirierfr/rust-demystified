#!/usr/bin/env bash
# Chapitre IV.5 : de Rust 1.86 à Rust 1.100.
#   ./demo.sh
# Compte les API stabilisées par version dans les sources de la bibliothèque
# standard (composant rust-src du compilateur stable), demande à nightly depuis quand
# chaque fonctionnalité du langage est stable, et compile les programmes de
# exemples/evolution/temoins avec Rust 1.85 à 1.99 et le compilateur stable
# (scripts de exemples/evolution/scripts). Les compilateurs et rust-src manquants
# sont installés par rustup. Nécessite rustup.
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
    (cd "$exemples/evolution" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p evolution --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p evolution)

echo
echo "== 1. quinze versions mesurées"
for v in 1.85.0 1.86.0 1.87.0 1.88.0 1.94.0 1.95.0 1.99.0 nightly; do rustup run $v rustc --version >/dev/null 2>&1 || rustup toolchain install $v --profile minimal >/dev/null 2>&1; done; rustup component add rust-src --toolchain stable >/dev/null 2>&1
compile() { local v=$1; shift; echo "-- rustc +$v $*"; (cd "$exemples/evolution" && rustc +$v --color never "$@" -o "$tmp/prog" 2>&1) || echo "(code de sortie : $?)"; }; execute() { echo "-- ./prog"; (cd "$exemples/evolution" && "$tmp/prog") || echo "(code de sortie : $?)"; rm -f "$tmp/prog"; }
bash "$exemples/evolution/scripts/stabilisations.sh" 86 100
bash "$exemples/evolution/scripts/sondes.sh" 86

echo
echo "== 2. le langage"
for v in 1.85.0 1.86.0; do compile $v --edition 2021 temoins/remontee.rs; [ -x "$tmp/prog" ] && execute; done; for v in 1.94.0 1.95.0; do compile $v --edition 2024 temoins/gardes.rs; [ -x "$tmp/prog" ] && execute; done; for v in 1.99.0 stable; do compile $v --edition 2024 temoins/jamais.rs; [ -x "$tmp/prog" ] && execute; done; true

echo
echo "== 3. la bibliothèque"
bash "$exemples/evolution/scripts/erreurs.sh" temoins/nouveautes.rs 1.85.0 1.86.0 1.87.0 1.88.0 1.94.0 1.95.0 1.99.0 stable
compile stable --edition 2024 temoins/nouveautes.rs; execute
for v in 1.99.0 stable; do compile $v --edition 2024 temoins/allocateur.rs; [ -x "$tmp/prog" ] && execute; done; true
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/mesure/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/langage/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/bibliotheque/resultats.txt"
