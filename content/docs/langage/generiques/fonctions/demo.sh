#!/usr/bin/env bash
# Chapitre II.9 : les génériques.
#   ./demo.sh
# Lance le dépôt générique de exemples/generiques, fait compiler les programmes
# de exemples/generiques/refus, puis compare deux programmes de 60 types : une
# fonction générique (une copie par type) ou la même avec dyn (une seule copie) :
# taille du binaire, temps de compilation, nombre de copies de la fonction.
# Nécessite Rust (cargo, rustc) et nm (binutils).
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
    (cd "$exemples/generiques" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p generiques --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p generiques)

echo
echo "== 1. fonctions et types génériques"
lance depot
refus sans_contrainte

echo
echo "== 2. contraintes"
refus contrainte_absente
refus ids_melanges

echo
echo "== 3. monomorphisation : 60 types, générique ou dyn"
for i in 1 2 3; do for b in mono_generique mono_dyn; do (cd "$exemples" && cargo clean -q --release -p generiques && cargo build --locked --release -p generiques --bin $b 2>&1 | sed -n "s/^ *Finished .* in \(.*\)$/   $b : compilé en \1/p"); done; done
(cd "$exemples" && cargo build --locked -q --release -p generiques); for b in mono_generique mono_dyn; do printf '   %-15s %7d octets, %2d copies de resume\n' $b $(stat -c %s "$CARGO_TARGET_DIR/release/$b") $(nm -C "$CARGO_TARGET_DIR/release/$b" | grep -c ' mono_[a-z]*::resume'); done
lance mono_generique
lance mono_dyn
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/fonctions/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/contraintes/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/monomorphisation/resultats.txt"
