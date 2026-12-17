#!/usr/bin/env bash
# Chapitre II.17 : FFI, unsafe et Miri.
#   ./demo.sh
# Compile la bibliothèque C de taxes de exemples/ffi/c (par build.rs), l'appelle
# depuis Rust à travers une API sûre, mesure le coût des appels, mesure
# get_unchecked contre l'indexation vérifiée, puis lance quatre défauts de code
# unsafe en release, en debug et sous Miri. Nécessite Rust (cargo, rustc), un
# compilateur C (cc) et Miri (rustup +nightly component add miri).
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
    (cd "$exemples/ffi" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p ffi --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p ffi)

echo
echo "== 1. appeler la bibliothèque C"
lance factures
refus extern_2024
refus sans_unsafe

echo
echo "== 2. écrire du code unsafe"
lance bornes
lance bornes

echo
echo "== 3. Miri"
for d in pointeur bornes alias sans-verification; do echo "-- defauts $d"; (cd "$exemples" && (cargo run --locked -q --release -p ffi --bin defauts -- $d 2>&1) 2>/dev/null | sed -e 's/^ *//' -e 's/^/   release : /'; (cargo run --locked -q -p ffi --bin defauts -- $d 2>&1) 2>/dev/null | grep -v '^note: \|^$\|^This indicates\|non-unwinding' | sed -e 's/^ *//' -e 's/^/   debug   : /'; echo '   Miri    :'; cargo +nightly miri run --locked -q -p ffi --bin defauts -- $d 2>&1 | grep -v '^$\|^note: ' | sed -n '1,/^ *= note: stack backtrace/p' | grep -v 'stack backtrace' | head -24) || true; done
echo "-- cargo +nightly miri test --lib"; (cd "$exemples" && cargo +nightly miri test --locked -p ffi --lib 2>&1 | grep -E '^test |^error: unsupported|^ *--> ffi|^ *= help: this means' )|| true
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g; s/alloc[0-9]+/allocN/g; s/<[0-9]+>/<N>/g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/appeler-c/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/unsafe/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/miri/resultats.txt"
