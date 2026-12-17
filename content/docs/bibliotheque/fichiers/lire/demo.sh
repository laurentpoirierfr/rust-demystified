#!/usr/bin/env bash
# Chapitre III.2 : fichiers et flux.
#   ./demo.sh
# Écrit un catalogue d'un million de lignes, directement ou par un BufWriter,
# le relit de trois façons (read_to_string, lines, read_line), compte les appels
# système avec strace, puis importe des catalogues bons et mauvais et manipule
# des chemins. Nécessite Rust (cargo, rustc), strace et Linux.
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
    (cd "$exemples/fichiers" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p fichiers --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p fichiers)

echo
echo "== 1. lire un catalogue d'un million de lignes"
(cd "$exemples" && cargo run --locked -q --release -p fichiers --bin ecrire -- "$tmp/catalogue.csv" tampon > /dev/null)
lance lire $tmp/catalogue.csv tout
lance lire $tmp/catalogue.csv lines
lance lire $tmp/catalogue.csv read_line
lance lire $tmp/catalogue.csv tout
lance lire $tmp/catalogue.csv lines
lance lire $tmp/catalogue.csv read_line
echo "-- appels système read sur le fichier (strace)"; for m in tout read_line; do strace -f -e trace=openat,read -o "$tmp/trace" "$CARGO_TARGET_DIR/release/lire" "$tmp/catalogue.csv" $m > /dev/null; fd=$(grep 'catalogue.csv' "$tmp/trace" | grep -o '= [0-9]*$' | tail -1 | tr -dc 0-9); printf '   %-10s %6d appels read\n' $m $(grep -c "read($fd," "$tmp/trace"); done

echo
echo "== 2. écrire"
lance ecrire $tmp/sortie.csv direct
lance ecrire $tmp/sortie.csv tampon
lance ecrire $tmp/sortie.csv direct
lance ecrire $tmp/sortie.csv tampon
echo "-- appels système write sur le fichier (strace)"; for m in direct tampon; do strace -f -e trace=openat,write -o "$tmp/trace" "$CARGO_TARGET_DIR/release/ecrire" "$tmp/sortie.csv" $m > /dev/null; fd=$(grep 'sortie.csv' "$tmp/trace" | grep -o '= [0-9]*$' | tail -1 | tr -dc 0-9); printf '   %-7s %8d appels write\n' $m $(grep -c "write($fd," "$tmp/trace"); done

echo
echo "== 3. chemins et erreurs"
lance importer $tmp/imports
refus chemin_str
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/lire/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/ecrire/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/chemins/resultats.txt"
