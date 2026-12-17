#!/usr/bin/env bash
# Chapitre IV.1 : de Rust 1.0 à l'édition 2018.
#   ./demo.sh
# Compile les programmes de exemples/evolution/temoins avec Rust 1.0.0, 1.12.0,
# 1.13.0, le compilateur stable et nightly, installés au besoin par rustup (profil
# minimal, environ 400 Mo chacun), et compare les dates des compilateurs au
# calendrier de six semaines. Nécessite rustup.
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
    (cd "$exemples/evolution" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p evolution --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p evolution)

echo
echo "== 1. la promesse de stabilité"
for v in 1.0.0 1.12.0 1.13.0 nightly; do rustup run $v rustc --version >/dev/null 2>&1 || rustup toolchain install $v --profile minimal >/dev/null 2>&1; done
compile() { local v=$1; shift; echo "-- rustc +$v $*"; (cd "$exemples/evolution" && rustc +$v --color never "$@" -o "$tmp/prog" 2>&1) || echo "(code de sortie : $?)"; }; execute() { echo "-- ./prog"; (cd "$exemples/evolution" && "$tmp/prog") || echo "(code de sortie : $?)"; rm -f "$tmp/prog"; }
for v in 1.0.0 stable; do echo "-- $(rustc +$v --version)"; compile $v temoins/stock.rs; execute; done
compile 1.0.0 temoins/debord.rs; execute; compile stable temoins/debord.rs

echo
echo "== 2. le train de six semaines"
args=''; for v in 1.0.0 1.12.0 1.13.0 stable; do args="$args $(rustc +$v -vV | sed -n 's/^release: //p')=$(rustc +$v -vV | sed -n 's/^commit-date: //p')"; done; echo "-- cargo run --bin train --$args"; (cd "$exemples" && cargo run --locked -q -p evolution --bin train -- $args)
for v in stable nightly; do echo "-- $(rustc +$v --version)"; compile $v --edition 2024 temoins/porte.rs; [ -x "$tmp/prog" ] && execute; done; true

echo
echo "== 3. l'opérateur ?"
for v in 1.12.0 1.13.0; do echo "-- $(rustc +$v --version)"; compile $v temoins/interrogation.rs; [ -x "$tmp/prog" ] && execute; done; true
for e in 2015 2018; do compile stable --edition $e temoins/essai.rs; [ -x "$tmp/prog" ] && execute; done; true
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/promesse/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/train/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/interrogation/resultats.txt"
