#!/usr/bin/env bash
# Chapitre V.15 : WebAssembly et embarqué.
#   ./demo.sh
# Compile les règles de promotion en module WebAssembly autonome et pour le
# navigateur (wasm-bindgen), les exécute dans wasmtime avec ses limites, puis teste
# la logique de la balance sur le PC et compile son micrologiciel Embassy pour un
# RP2040. Nécessite cargo, les cibles wasm32-unknown-unknown et thumbv6m-none-eabi,
# et wasm-bindgen-cli 0.2.130 (cargo install wasm-bindgen-cli --version 0.2.130).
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
    (cd "$exemples/wasm-hote" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p wasm-hote --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p wasm-hote)

echo
echo "== 1. un module WebAssembly"
(cd "$exemples" && cargo build --locked -q --release -p promotions --features module --target wasm32-unknown-unknown && cargo build --locked -q --release -p promotions-navigateur --target wasm32-unknown-unknown); echo "-- cargo build --target wasm32-unknown-unknown"; echo "   promotions.wasm (sans std, 4 règles)            $(stat -c %s "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/promotions.wasm") octets"; echo "   promotions_navigateur.wasm (std, chaînes)       $(stat -c %s "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/promotions_navigateur.wasm") octets"
echo "-- wasm-bindgen --target web : $(wasm-bindgen --version)"; wasm-bindgen --target web --out-dir "$tmp/pkg" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/promotions_navigateur.wasm"; for f in promotions_navigateur_bg.wasm promotions_navigateur.js promotions_navigateur.d.ts; do echo "   $f : $(stat -c %s "$tmp/pkg/$f") octets"; done; echo "-- promotions_navigateur.d.ts, les fonctions"; grep "^export function" "$tmp/pkg/promotions_navigateur.d.ts" | sed "s/^/   /"

echo
echo "== 2. wasmtime, un bac à sable"
echo "-- cargo run --release -p wasm-hote -- promotions.wasm"; (cd "$exemples" && cargo run --locked -q --release -p wasm-hote -- "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/promotions.wasm" 2>&1)

echo
echo "== 3. une balance sans système d'exploitation"
echo "-- cargo test -p balance (sur le PC)"; (cd "$exemples" && cargo test --locked -q -p balance 2>&1) | grep -E "^test |test result" | sed -E "s/finished in [0-9.]+s/finished in …s/; s/^/   /"
echo "-- cargo build --release (micrologiciel, cible thumbv6m-none-eabi)"; (cd "$exemples/embarque/firmware" && CARGO_TARGET_DIR="$tmp/firmware" cargo build --locked -q --release); f="$tmp/firmware/thumbv6m-none-eabi/release/firmware-balance"; file -b "$f" | sed "s/^/   /"; size -A "$f" | grep -E "^\.(vector_table|boot2|text|rodata|data|bss) " | sed "s/^/   /"
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/module/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/wasmtime/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/embarque/resultats.txt"
