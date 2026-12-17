#!/usr/bin/env bash
# Chapitre I.5 : le programme « panier », de cargo new à la dépendance.
#   ./demo.sh
# Rejoue le chapitre dans un dossier temporaire : cargo new, la première
# version (prix en f64), le test qui échoue, puis cargo add rust_decimal et la
# version corrigée. Nécessite Rust (cargo) et l'accès à crates.io.
# La sortie est découpée en trois fichiers, un par page du chapitre :
# programme/ (étapes 1 et 2), test/ (étape 3), dependance/ (étapes 4 et 5).
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
page=$(cd "$(dirname "$0")/.." && pwd)
sources=$(cd "$(dirname "$0")/../../../../../exemples/premier-programme" && pwd)
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
sortie="$tmp/sortie.txt"

{
cd "$tmp"
echo "== $(cargo --version)"

echo
echo "== 1. cargo new panier"
cargo new panier 2>&1
cd panier
find . -path ./.git -prune -o -type f -print | sort
echo "-- Cargo.toml"
cat Cargo.toml
echo "-- cargo run"
cargo run 2>&1

echo
echo "== 2. première version : les prix en f64"
cp "$sources/etapes/flottant/lib.rs" src/lib.rs
cp "$sources/src/main.rs" src/main.rs
echo '-- cargo run -q -- "Café en grains:3:10.10" "Filtre:1:0.20"'
cargo run -q -- "Café en grains:3:10.10" "Filtre:1:0.20"
echo '-- cargo run -q -- "Filtre:trois:4.50"'
cargo run -q -- "Filtre:trois:4.50" 2>&1 || echo "(code de sortie : $?)"

echo
echo "== 3. cargo test"
mkdir -p tests && cp "$sources/tests/panier.rs" tests/
cargo test 2>&1 || echo "(code de sortie : $?)"

echo
echo "== 4. cargo add rust_decimal@1.43.0"
cargo add rust_decimal@1.43.0 2>&1
echo "-- Cargo.toml, [dependencies]"
sed -n '/^\[dependencies\]/,$p' Cargo.toml
cp "$sources/src/lib.rs" src/lib.rs
echo "-- cargo test -q"
cargo test -q 2>&1
echo '-- cargo run -q -- "Café en grains:3:10.10" "Filtre:1:0.20"'
cargo run -q -- "Café en grains:3:10.10" "Filtre:1:0.20"

echo
echo "== 5. cargo tree"
cargo tree 2>&1
echo "-- Cargo.lock : $(grep -c '^\[\[package\]\]' Cargo.lock) paquets verrouillés, dont"
grep -A1 '^name = "rust_decimal"' Cargo.lock
} > "$sortie"

# Le dossier temporaire change à chaque exécution : il est remplacé par ~/projets.
sed -i "s#$tmp#~/projets#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 3; } > "$page/programme/resultats.txt"
{ echo "$entete"; echo; etape 3 4; } > "$page/test/resultats.txt"
{ echo "$entete"; echo; etape 4 9; } > "$page/dependance/resultats.txt"
