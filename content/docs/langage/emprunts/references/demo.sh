#!/usr/bin/env bash
# Chapitre II.4 : les emprunts.
#   ./demo.sh
# Lance les programmes de exemples/emprunts, fait compiler les programmes
# refusés de exemples/emprunts/refus, puis compare le même stock partagé par
# huit fils d'exécution : en Go (data race accepté, puis détecté par -race) et
# en Rust (refusé, puis corrigé). Nécessite Rust et Go.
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
    (cd "$exemples/emprunts" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    echo "-- cargo run --bin $1"
    (cd "$exemples" && cargo run --locked -q --release -p emprunts --bin "$1" 2>&1)
}

{
echo "== $(rustc --version), $(go version | cut -d' ' -f3), $(nproc) fils"
(cd "$exemples" && cargo build --locked -q --release -p emprunts)
(cd "$exemples/emprunts/go" && go build -o "$tmp/stock-go" ./cmd/stock && go build -race -o "$tmp/stock-go-race" ./cmd/stock \
    && go build -o "$tmp/panier-go" ./cmd/panier)

echo
echo "== 1. lire et modifier sans prendre"
lance references

echo
echo "== 2. la règle : plusieurs lecteurs ou un seul écrivain"
refus iteration
lance offerts
refus deux_ecrivains
lance fin_emprunt

echo
echo "== 3. le data race : Go, puis Rust"
echo "-- Go : go run ./cmd/stock (100 000 - 8 × 12 500, attendu : 0)"
"$tmp/stock-go"
echo "-- Go : go run ./cmd/panier (8 goroutines, une map)"
for i in 1 2 3; do
    printf '   exécution %d : ' "$i"
    ("$tmp/panier-go" 2>&1 || true) | head -1
done
echo "-- Go : go run -race ./cmd/stock"
("$tmp/stock-go-race" 2>&1 || echo "(code de sortie : $?)") | sed -n '1,7p; /^   essai 1/p; /^Found/p; /code de sortie/p'
echo "-- Rust : la même boucle, sans protection"
refus fils
echo "-- Rust : avec un compteur atomique"
lance stock
} > "$sortie"

# Adresses, numéros de goroutine et chemins changent d'une machine ou d'une
# exécution à l'autre.
sed -i -E "s#$HOME#~#g; s#$tmp#~/tmp#g; s#0x[0-9a-f]{6,}#0x…#g; s#goroutine [0-9]+#goroutine …#g; s#\+0x[0-9a-f]+\$#+0x…#" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/references/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/regle/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/concurrence/resultats.txt"
