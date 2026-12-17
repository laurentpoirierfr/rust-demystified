#!/usr/bin/env bash
# Chapitre III.7 : tracing.
#   ./demo.sh
# Lance les programmes de exemples/traces : des événements filtrés par niveau
# et par cible, en texte et en JSON, et leur coût ; trois commandes traitées en
# même temps, sans span puis avec ; ce qui fuit dans les journaux et comment
# l'empêcher. Compile aussi l'exemple refusé. Nécessite Rust (cargo).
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
    (cd "$exemples/traces" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p traces --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p traces)

echo
echo "== 1. des événements structurés"
lance evenements

echo
echo "== 2. les spans d'une commande"
lance spans

echo
echo "== 3. pas de données sensibles"
lance secrets
echo "-- cargo build --features refus --example secret_affiche"; (cd "$exemples" && cargo build --locked -q -p traces --features refus --example secret_affiche 2>&1 | sed -n '1,10p') || true
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/evenements/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/spans/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/secrets/resultats.txt"
