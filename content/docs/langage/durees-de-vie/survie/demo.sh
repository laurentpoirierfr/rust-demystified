#!/usr/bin/env bash
# Chapitre II.5 : les durées de vie.
#   ./demo.sh
# Fait compiler les programmes refusés de exemples/durees-de-vie/refus, lance
# les programmes du chapitre, et mesure l'import d'un catalogue d'un million
# de lignes, en empruntant au texte ou en copiant chaque champ (allocations
# comptées par un allocateur compteur, temps : meilleur de 5 passages).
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
    (cd "$exemples/durees-de-vie" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    echo "-- cargo run --release --bin $1"
    (cd "$exemples" && cargo run --locked -q --release -p durees-de-vie --bin "$1" 2>&1)
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p durees-de-vie)

echo
echo "== 1. une référence qui survit"
refus survit
refus retour_local

echo
echo "== 2. les annotations"
refus sans_annotation
lance etiquettes

echo
echo "== 3. les structures qui empruntent, et 'static"
for i in 1 2 3; do lance import; done
refus fil_static
} > "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/survie/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/annotations/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/structures/resultats.txt"
