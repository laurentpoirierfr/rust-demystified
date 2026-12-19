#!/usr/bin/env bash
# Chapitre V.16 : Rust et l'IA.
#   ./demo.sh
# Exécute en local, sur le processeur, un modèle de langage (Qwen2.5-0.5B-Instruct)
# et trois modèles de plongements (multilingual-e5), puis un agent qui appelle le
# serveur MCP de la boutique. Les modèles (environ 4,7 Go) sont téléchargés une fois
# dans ~/.cache/huggingface. Nécessite cargo et un accès au réseau au premier passage.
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
    (cd "$exemples/ia" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p ia --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p ia)

echo
echo "== 1. un modèle de langage sur le processeur"
(cd "$exemples" && cargo build --locked -q --release -p ia --bins)
echo "-- cargo run --release -p ia --bin generer"; (cd "$exemples" && cargo run --locked -q --release -p ia --bin generer 2>&1)

echo
echo "== 2. chercher par le sens"
echo "-- cargo run --release -p ia --bin rechercher"; (cd "$exemples" && cargo run --locked -q --release -p ia --bin rechercher 2>&1)

echo
echo "== 3. un serveur MCP pour la boutique"
echo "-- mcp-serveur, à la main : une requête JSON-RPC par ligne"; { printf "%s\n" '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"terminal","version":"1"}}}' '{"jsonrpc":"2.0","method":"notifications/initialized"}' '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"consulter_produit","arguments":{"reference":"THE-0007"}}}' '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"consulter_produit","arguments":{"ref":"THE-0007"}}}'; sleep 1; } | timeout 10 "$CARGO_TARGET_DIR/release/mcp-serveur" | while read -r l; do echo "   ← $l"; done || true
echo "-- cargo run --release -p ia --bin agent"; (cd "$exemples" && cargo run --locked -q --release -p ia --bin agent 2>&1)
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/modele/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/plongements/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/mcp/resultats.txt"
