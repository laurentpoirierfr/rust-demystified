#!/usr/bin/env bash
# Chapitre III.5 : Tokio.
#   ./demo.sh
# Lance les programmes de exemples/tokio-boutique : un appel bloquant dans une
# tâche, puis dans spawn_blocking ; la chaîne de préparation (canal borné,
# oneshot, watch, timeout) ; l'arrêt propre sur SIGINT et SIGTERM envoyés par le
# script. Compile aussi l'exemple refusé. Nécessite Rust (cargo, rustc) et Linux.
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
    (cd "$exemples/tokio-boutique" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p tokio-boutique --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p tokio-boutique)

echo
echo "== 1. des tâches qui ne bloquent pas"
lance bloquer bloquant
lance bloquer spawn_blocking
lance bloquer bloquant
lance bloquer spawn_blocking
echo "-- cargo build --features refus --example rc_tache"; (cd "$exemples" && cargo build --locked -q -p tokio-boutique --features refus --example rc_tache 2>&1 | sed -n '1,19p') || true

echo
echo "== 2. canaux et délais"
lance preparation
lance preparation

echo
echo "== 3. l'arrêt propre"
for cas in 'INT 200' 'TERM 3000'; do set -- $cas; echo "-- arret $2 ; kill -$1 après 330 ms"; "$CARGO_TARGET_DIR/release/arret" $2 & pid=$!; sleep 0.33; kill -$1 $pid; wait $pid || echo "(code de sortie : $?)"; done
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/taches/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/canaux/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/arret/resultats.txt"
