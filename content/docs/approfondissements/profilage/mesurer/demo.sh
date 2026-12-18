#!/usr/bin/env bash
# Chapitre V.8 : profilage et performance.
#   ./demo.sh
# Profile la recherche dans un catalogue de 50 000 produits avec pprof (par
# échantillonnage, sans droits particuliers), écrit les graphes de flammes dans le
# dossier de la page mesurer, compte les allocations avec dhat, puis compare les
# profils de compilation et lance le banc d'essai criterion. Nécessite cargo.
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
    (cd "$exemples/profilage" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p profilage --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p profilage)

echo
echo "== 1. où passe le temps"
echo "-- cargo run --profile profilage --bin profil naif (deux passages)"; for i in 1 2; do (cd "$exemples" && cargo run --locked -q --profile profilage -p profilage --bin profil naif "$page/mesurer/flammes-naif.svg"); done
echo "-- cargo run --profile profilage --bin profil rapide"; (cd "$exemples" && cargo run --locked -q --profile profilage -p profilage --bin profil rapide "$page/mesurer/flammes-rapide.svg")

echo
echo "== 2. les allocations"
lance allocations

echo
echo "== 3. profils de compilation et banc d'essai"
echo "-- cargo run --profile <profil> --bin chrono"; for p in dev release optimise; do (cd "$exemples" && cargo run --locked -q --profile $p -p profilage --bin chrono $p); done
echo "-- cargo bench --bench recherche"; (cd "$exemples" && cargo bench --locked -q -p profilage --bench recherche -- --warm-up-time 1 --measurement-time 4 --noplot 2>&1) | grep -E "time:|outliers" | sed "s/^/   /"
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/mesurer/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/allocations/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/compilation/resultats.txt"
