#!/usr/bin/env bash
# Chapitre IV.3 : l'édition 2021.
#   ./demo.sh
# Compile les programmes de exemples/evolution/temoins en éditions 2018 et 2021,
# et avec Rust 1.46.0, 1.47.0, 1.50.0, 1.51.0, 1.64.0 et 1.65.0 ; migre une crate de
# 2018 avec cargo fix --edition. Les compilateurs manquants sont installés par rustup
# (profil minimal, environ 400 Mo chacun). Nécessite rustup.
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
echo "== 1. l'édition 2021"
for v in 1.46.0 1.47.0 1.50.0 1.51.0 1.64.0 1.65.0; do rustup run $v rustc --version >/dev/null 2>&1 || rustup toolchain install $v --profile minimal >/dev/null 2>&1; done
compile() { local v=$1; shift; echo "-- rustc +$v $*"; (cd "$exemples/evolution" && rustc +$v --color never "$@" -o "$tmp/prog" 2>&1) || echo "(code de sortie : $?)"; }; execute() { echo "-- ./prog"; (cd "$exemples/evolution" && "$tmp/prog") || echo "(code de sortie : $?)"; rm -f "$tmp/prog"; }
for e in 2018 2021; do compile stable --edition $e temoins/tableau.rs; [ -x "$tmp/prog" ] && execute; done; true
for e in 2018 2021; do compile stable --edition $e temoins/capture.rs; [ -x "$tmp/prog" ] && execute; done; true
d="$tmp/boutique"; cargo new -q --vcs none --edition 2018 "$d"; cp "$exemples/evolution/temoins/migration2018.rs" "$d/src/main.rs"; cp "$d/src/main.rs" "$tmp/avant.rs"; echo '-- cargo run (édition 2018)'; (cd "$d" && cargo run -q 2>&1); echo '-- cargo fix --edition'; (cd "$d" && cargo fix -q --edition --allow-no-vcs 2>&1); diff -u --label avant --label après "$tmp/avant.rs" "$d/src/main.rs" || true; sed -i 's/edition = "2018"/edition = "2021"/' "$d/Cargo.toml"; echo '-- cargo run (édition 2021)'; (cd "$d" && cargo run -q 2>&1)

echo
echo "== 2. les génériques constants"
for v in 1.46.0 1.47.0; do compile $v temoins/trente_trois.rs; [ -x "$tmp/prog" ] && execute; done; for v in 1.50.0 1.51.0; do compile $v --edition 2018 temoins/constantes.rs; [ -x "$tmp/prog" ] && execute; done; true

echo
echo "== 3. let else et les types associés génériques"
for v in 1.64.0 1.65.0; do compile $v --edition 2021 temoins/sinon.rs; [ -x "$tmp/prog" ] && execute; done; for v in 1.64.0 1.65.0; do compile $v --edition 2021 temoins/gat.rs; [ -x "$tmp/prog" ] && execute; done; true
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/edition/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/constantes/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/gat/resultats.txt"
