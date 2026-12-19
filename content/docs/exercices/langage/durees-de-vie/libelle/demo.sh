#!/usr/bin/env bash
# Chapitre VI.5 : exercices du chapitre II.5.
#   ./demo.sh
# Fait passer les tests des solutions, et montre les refus du compilateur
# que les exercices demandent de corriger.
# La sortie est découpée en un resultats.txt par page du chapitre.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH" LC_ALL=C
page=$(cd "$(dirname "$0")/.." && pwd)
exemples=$(cd "$(dirname "$0")/../../../../../../exemples" && pwd)
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
export CARGO_TARGET_DIR="$tmp/target"
sortie="$tmp/sortie.txt"

refus() {
    echo "-- rustc --edition 2024 refus/$1.rs"
    (cd "$exemples/exercices" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p exercices --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p exercices)

echo
echo "== 1. Le libellé qui ne survit pas"
refus vi05_libelle
echo "-- cargo test vi05_durees_de_vie::libelle::"; (cd "$exemples" && cargo test --locked -q -p exercices --lib "vi05_durees_de_vie::libelle::" -- --test-threads=1 --format=pretty 2>/dev/null | grep -E "^test |^test result" | sed -E "s/[0-9]+ filtered out/… filtered out/; s/finished in [0-9.]+s/finished in …s/; s/^/   /")

echo
echo "== 2. Deux descriptions, une référence"
refus vi05_annotation
echo "-- cargo test vi05_durees_de_vie::annotation::"; (cd "$exemples" && cargo test --locked -q -p exercices --lib "vi05_durees_de_vie::annotation::" -- --test-threads=1 --format=pretty 2>/dev/null | grep -E "^test |^test result" | sed -E "s/[0-9]+ filtered out/… filtered out/; s/finished in [0-9.]+s/finished in …s/; s/^/   /")

echo
echo "== 3. L'import sans copie"
echo "-- cargo test vi05_durees_de_vie::import::"; (cd "$exemples" && cargo test --locked -q -p exercices --lib "vi05_durees_de_vie::import::" -- --test-threads=1 --format=pretty 2>/dev/null | grep -E "^test |^test result" | sed -E "s/[0-9]+ filtered out/… filtered out/; s/finished in [0-9.]+s/finished in …s/; s/^/   /")
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/libelle/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/annotation/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/import/resultats.txt"
