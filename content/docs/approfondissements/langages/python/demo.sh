#!/usr/bin/env bash
# Chapitre V.18 : Rust et les autres langages.
#   ./demo.sh
# Les règles de prix de la boutique (langages/boutique-tarif) appelées depuis
# Python (PyO3 et maturin), C (en-tête généré par cbindgen), C++ (cxx) et Go (cgo).
# Nécessite cargo, uv (qui télécharge maturin 1.16.0), Python 3.10 ou plus,
# gcc et g++ avec AddressSanitizer, et Go.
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
    (cd "$exemples/boutique-c" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p boutique-c --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p boutique-c)

echo
echo "== 1. Python avec PyO3"
echo "-- maturin develop --release : construit le module et l’installe dans un environnement virtuel"; uv venv -q "$tmp/venv"; VIRTUAL_ENV="$tmp/venv" uvx -q --from "maturin==1.16.0" maturin develop -q --release -m "$exemples/langages/boutique-py/Cargo.toml" >/dev/null 2>&1; so=$(find "$tmp/venv" -name "boutique_rs*.so" | head -1); echo "   $(basename "$so") : $(stat -c %s "$so") octets, pour $("$tmp/venv/bin/python" --version)"
"$tmp/venv/bin/python" "$exemples/langages/boutique-py/python/demo.py"

echo
echo "== 2. C et C++"
echo "-- cargo build --release -p boutique-c : en-tête et bibliothèques"; h="$exemples/langages/boutique-c/include/boutique.h"; echo "   include/boutique.h : $(grep -c "^[a-z].*boutique_[a-z_]*(" "$h") fonctions, $(grep -c "^typedef" "$h") type opaque"; for f in libboutique_c.a libboutique_c.so; do echo "   $f : $(stat -c %s "$CARGO_TARGET_DIR/release/$f") octets"; done
echo "-- gcc -O2 main.c libboutique_c.a"; gcc -O2 -I"$exemples/langages/boutique-c/include" -o "$tmp/main" "$exemples/langages/boutique-c/c/main.c" "$CARGO_TARGET_DIR/release/libboutique_c.a" -lm; "$tmp/main"; strip -o "$tmp/main-s" "$tmp/main"; echo "   programme C, sans symboles : $(stat -c %s "$tmp/main-s") octets"
echo "-- gcc -fsanitize=address oubli.c : le panier n’est jamais libéré"; gcc -g -fsanitize=address -I"$exemples/langages/boutique-c/include" -o "$tmp/oubli" "$exemples/langages/boutique-c/c/oubli.c" "$CARGO_TARGET_DIR/release/libboutique_c.a" -lm; ("$tmp/oubli" 2>&1 || true) | grep -E "total|ERROR: LeakSanitizer|leak of|#1 .* in boutique|^SUMMARY" | sed -E 's/==[0-9]+==/==…==/; s/0x[0-9a-f]+/0x…/g; s/ \(\/[^)]*\)//; s/ \(BuildId: [0-9a-f]+\)//' | sed "s/^ */   /"
echo "-- cargo run --release -p boutique-cpp : Rust et C++ avec cxx"; (cd "$exemples" && cargo run --locked -q --release -p boutique-cpp 2>&1)
echo "-- le pont déclare Result<u32> pour prix_achat, qui rend un uint64_t en C++"; l="$tmp/lang"; mkdir -p "$l"; cp -r "$exemples/langages/boutique-cpp" "$exemples/langages/boutique-tarif" "$l/"; cp "$exemples/Cargo.lock" "$l/"; printf "[workspace]\nresolver = \"3\"\nmembers = [\"boutique-cpp\", \"boutique-tarif\"]\n\n[workspace.package]\nrust-version = \"1.100\"\nlicense = \"MIT\"\n" > "$l/Cargo.toml"; sed -i "s/reference: &str) -> Result<u64>;$/reference: \&str) -> Result<u32>;/" "$l/boutique-cpp/src/main.rs"; (cd "$l" && CARGO_TARGET_DIR="$tmp/t-cpp" cargo build --offline -p boutique-cpp 2>&1 | grep -m1 "error: cannot convert" | sed -E "s/.*(error: cannot convert '[^']+').*( to '[^']+').*/   \1\2/" || true)

echo
echo "== 3. Go avec cgo"
echo "-- CGO_LDFLAGS=libboutique_c.a go run ."; (cd "$exemples/langages/go" && CGO_LDFLAGS="$CARGO_TARGET_DIR/release/libboutique_c.a" go run . 2>&1)
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/python/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/c-cpp/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/go/resultats.txt"
