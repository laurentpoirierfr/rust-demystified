#!/usr/bin/env bash
# Chapitre V.1 : Rust idiomatique.
#   ./demo.sh
# Lance les programmes de exemples/idiomatique (nouveaux types, état encodé
# dans le type, constructeur), montre les refus du compilateur, puis passe clippy
# sur un programme plein d'anti-motifs, le corrige avec cargo clippy --fix dans un
# dossier temporaire et affiche la différence.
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
    (cd "$exemples/idiomatique" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p idiomatique --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p idiomatique)

echo
echo "== 1. des nouveaux types"
lance types
echo "-- cargo build --features demonstrations --example quantite_prix"; (cd "$exemples" && cargo build --locked -q -p idiomatique --features demonstrations --example quantite_prix 2>&1) || true

echo
echo "== 2. l'état dans le type"
lance etats
echo "-- cargo build --features demonstrations --example expedier_panier"; (cd "$exemples" && cargo build --locked -q -p idiomatique --features demonstrations --example expedier_panier 2>&1) || true

echo
echo "== 3. la relecture"
echo "-- cargo run --features demonstrations --example anti_motifs"; (cd "$exemples" && cargo run --locked -q -p idiomatique --features demonstrations --example anti_motifs)
echo "-- cargo clippy --features demonstrations --example anti_motifs"; (cd "$exemples" && cargo clippy --locked -q -p idiomatique --features demonstrations --example anti_motifs 2>&1 || true) | bash "$exemples/idiomatique/scripts/lints.sh"
echo "-- clippy-driver -W help : lints par niveau par défaut"; clippy-driver -W help 2>/dev/null | grep -E "^ *clippy::[a-z0-9-]+ +(allow|warn|deny) " | awk '{n[$2]++; t++} END {printf "   %d lints : %d deny, %d warn, %d allow\n", t, n["deny"], n["warn"], n["allow"]}'
echo "-- cargo clippy … -- -W clippy::pedantic"; (cd "$exemples" && cargo clippy --locked -q -p idiomatique --features demonstrations --example anti_motifs -- -W clippy::pedantic 2>&1 || true) | bash "$exemples/idiomatique/scripts/lints.sh"
(cd "$tmp" && cargo new -q --vcs none anti && cp "$exemples/idiomatique/demonstrations/anti_motifs.rs" anti/src/main.rs && cd anti && echo "-- cargo clippy --fix && cargo fmt" && cargo clippy -q --fix --allow-no-vcs >/dev/null 2>&1; cargo fmt; diff -u --label avant --label après "$exemples/idiomatique/demonstrations/anti_motifs.rs" src/main.rs; echo "-- cargo clippy (après --fix)"; (cargo clippy -q 2>&1 || true) | bash "$exemples/idiomatique/scripts/lints.sh"; echo "-- cargo run"; cargo run -q) || true
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/types/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/etats/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/relecture/resultats.txt"
