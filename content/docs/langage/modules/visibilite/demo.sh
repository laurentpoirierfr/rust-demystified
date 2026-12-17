#!/usr/bin/env bash
# Chapitre II.15 : modules et crates.
#   ./demo.sh
# Montre l'arbre des modules de exemples/boutique-noyau (crate boutique-noyau), lance
# le programme caisse avec et sans la fonctionnalité promotions, fait compiler les
# programmes de refus (dans la crate et depuis une autre crate), lance les tests
# et les exemples de la documentation, puis prépare le paquet à publier avec
# cargo package. Nécessite Rust (cargo, rustc).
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
    (cd "$exemples/boutique-noyau" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p boutique-noyau --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q --release -p boutique-noyau)

echo
echo "== 1. modules et visibilité"
echo "-- arbre des sources"; (cd "$exemples/boutique-noyau" && find src -name '*.rs' | sort | sed 's/^/   /')
lance caisse
refus champ_prive
refus module_prive

echo
echo "== 2. crates, tests et fonctionnalités"
echo "-- rustc --extern noyau=libnoyau.rlib externe/marge.rs"; (cd "$exemples/boutique-noyau" && rustc --edition 2024 --color never --crate-type bin --extern noyau="$CARGO_TARGET_DIR/release/libnoyau.rlib" -L "$CARGO_TARGET_DIR/release/deps" --out-dir "$tmp" externe/marge.rs 2>&1) || echo "(code de sortie : $?)"
echo "-- cargo test -p boutique-noyau"; (cd "$exemples" && cargo test --locked -p boutique-noyau 2>&1 | grep -E '^(test |running|   Doc-tests)' | sed 's/; finished in .*//')
echo "-- cargo run --release --features promotions --bin caisse"; (cd "$exemples" && cargo run --locked -q --release -p boutique-noyau --features promotions --bin caisse 2>&1 | tail -1)

echo
echo "== 3. publier"
echo "-- cargo package --list"; (cd "$exemples" && cargo package --locked --offline --allow-dirty -p boutique-noyau --list 2>&1 | sed 's/^/   /')
echo "-- cargo package"; (cd "$exemples" && cargo package --locked --offline --allow-dirty -p boutique-noyau 2>&1 | sed -e 's/^ *//' -e 's/ ([/~].*)$//' -e 's/ in [0-9.]*s$//' | grep -v '^Updating\|^Locking')
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/visibilite/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/crates/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/publier/resultats.txt"
