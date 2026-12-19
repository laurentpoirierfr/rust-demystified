#!/usr/bin/env bash
# Annexe A : l'aide-mémoire.
#   ./demo.sh
# Compile et teste les extraits de l'aide-mémoire (exemples/aide-memoire),
# puis affiche les versions des outils utilisés par le livre. Nécessite cargo et rustup.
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
    (cd "$exemples/aide-memoire" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p aide-memoire --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p aide-memoire)

echo
echo "== 1. la syntaxe"
echo "-- cargo test -p aide-memoire syntaxe::"; (cd "$exemples" && cargo test --locked -q -p aide-memoire --lib "syntaxe::" -- --test-threads=1 --format=pretty 2>/dev/null | grep -E "^test |^test result" | sed -E "s/[0-9]+ filtered out/… filtered out/; s/finished in [0-9.]+s/finished in …s/; s/^/   /")

echo
echo "== 2. les idiomes"
echo "-- cargo test -p aide-memoire idiomes::"; (cd "$exemples" && cargo test --locked -q -p aide-memoire --lib "idiomes::" -- --test-threads=1 --format=pretty 2>/dev/null | grep -E "^test |^test result" | sed -E "s/[0-9]+ filtered out/… filtered out/; s/finished in [0-9.]+s/finished in …s/; s/^/   /")

echo
echo "== 3. les commandes"
echo "-- les versions"; for c in "rustup --version" "rustc --version" "cargo --version" "cargo fmt --version" "cargo clippy --version" "rustdoc --version"; do echo "   $ $c"; $c 2>/dev/null | head -1 | sed "s/^/   /"; done
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/syntaxe/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/idiomes/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/commandes/resultats.txt"
