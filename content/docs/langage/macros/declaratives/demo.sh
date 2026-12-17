#!/usr/bin/env bash
# Chapitre II.16 : les macros.
#   ./demo.sh
# Lance le programme vitrine de exemples/macros (catalogue!, compte!, plus_port!,
# #[derive(Fiche)]), les dix tests générés par cas_de_remise!, fait compiler les
# programmes de refus, mesure la compilation de la macro procédurale et de syn,
# puis montre le code produit par l'expansion (ce que fait cargo expand).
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
    (cd "$exemples/macros" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p macros --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p macros)

echo
echo "== 1. les macros déclaratives"
echo "-- cargo run --release --bin vitrine"; (cd "$exemples" && cargo run --locked -q --release -p macros --bin vitrine 2>&1 | sed '/derive(Fiche)/,$d')
refus motif
echo "-- cargo test --test remises"; (cd "$exemples" && cargo test --locked --release -p macros --test remises 2>&1 | grep -E '^test [a-z_]+ \.\.\.' | sort; cargo test --locked -q --release -p macros --test remises 2>&1 | grep 'test result' | sed 's/; finished in .*//')

echo
echo "== 2. une macro procédurale : #[derive(Fiche)]"
echo "-- cargo run --release --bin vitrine"; (cd "$exemples" && cargo run --locked -q --release -p macros --bin vitrine 2>&1 | sed -n '/derive(Fiche)/,$p')
echo "-- rustc --extern boutique_derive=libboutique_derive.so refus/fiche_enum.rs"; so=$(find "$CARGO_TARGET_DIR/release" -name 'libboutique_derive*.so' | head -1); (cd "$exemples/macros" && rustc --edition 2024 --color never --extern boutique_derive="$so" --out-dir "$tmp" refus/fiche_enum.rs 2>&1) || echo "(code de sortie : $?)"
echo "-- compilation depuis zéro, trois fois"; for i in 1 2 3; do (cd "$exemples" && cargo clean -q --release -p syn -p quote -p proc-macro2 -p unicode-ident -p boutique-derive && cargo build --locked --release -p boutique-derive 2>&1 | sed -n 's/^ *Finished .* in \(.*\)$/   syn, quote, proc-macro2 et boutique-derive : \1/p'); done

echo
echo "== 3. voir l'expansion"
echo "-- RUSTC_BOOTSTRAP=1 cargo rustc --bin vitrine -- -Zunpretty=expanded"; (cd "$exemples" && RUSTC_BOOTSTRAP=1 cargo rustc --locked -q -p macros --bin vitrine --profile=check -- -Zunpretty=expanded 2>/dev/null > "$tmp/vitrine.rs"); echo "   vitrine.rs : $(wc -l < "$exemples/macros/src/bin/vitrine.rs") lignes écrites, $(wc -l < "$tmp/vitrine.rs") lignes après expansion"; echo "-- impl Client, généré par #[derive(Fiche)]"; sed -n '/^impl Client/,/^}/p' "$tmp/vitrine.rs"; echo "-- catalogue!, compte! et plus_port!, développés"; sed -n '/^fn main/,/^    let alice/p' "$tmp/vitrine.rs" | grep -v '^    let alice'
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/declaratives/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/procedurales/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/expansion/resultats.txt"
