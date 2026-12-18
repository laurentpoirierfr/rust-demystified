#!/usr/bin/env bash
# Chapitre V.9 : les coulisses de Rust.
#   ./demo.sh
# Affiche la disposition des types en mémoire, le contenu de pointeurs larges et
# de vtables, le MIR d'une fonction, et le vérificateur d'emprunts actuel face à
# Polonius. Les programmes de exemples/coulisses lisent des détails que le langage
# ne garantit pas : les résultats valent pour cette version du compilateur.
# Nécessite cargo, et la chaîne nightly (rustup toolchain install nightly).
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
    (cd "$exemples/coulisses" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p coulisses --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p coulisses)

echo
echo "== 1. la disposition en mémoire"
lance disposition
echo "-- $(rustc +nightly --version)"; echo "-- rustc +nightly -Zprint-type-sizes rustc/tailles.rs"; (cd "$exemples/coulisses/rustc" && rustc +nightly --edition 2024 -Zprint-type-sizes --out-dir "$tmp" tailles.rs) | grep -A8 'type: `Paiement`' | sed "s/^/   /"

echo
echo "== 2. pointeurs larges et vtables"
lance vtables

echo
echo "== 3. le MIR et le vérificateur d'emprunts"
echo "-- rustc --emit=mir rustc/desucrage.rs"; (cd "$exemples/coulisses/rustc" && rustc --edition 2024 --crate-type lib --emit=mir -o "$tmp/desucrage.mir" desucrage.rs); sed -n "/^fn quantite/,\$p" "$tmp/desucrage.mir" | grep -v -e "^ *scope" -e "^ *}$" -e "^ *debug" -e "^$" | sed "s/^/   /"
echo "-- rustc rustc/nll.rs, puis exécution"; (cd "$exemples/coulisses/rustc" && rustc --edition 2024 --out-dir "$tmp" nll.rs) && "$tmp/nll" | sed "s/^/   /"
refus invalidation
refus cache
echo "-- rustc +nightly -Zpolonius refus/cache.rs, puis exécution"; (cd "$exemples/coulisses/refus" && rustc +nightly --edition 2024 -Zpolonius --out-dir "$tmp" cache.rs 2>&1) && "$tmp/cache" | sed "s/^/   /"
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/memoire/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/vtables/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/mir-emprunts/resultats.txt"
