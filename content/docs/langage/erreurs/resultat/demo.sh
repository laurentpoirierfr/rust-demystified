#!/usr/bin/env bash
# Chapitre II.7 : la gestion des erreurs.
#   ./demo.sh
# Lance les programmes de exemples/erreurs (panique, commandes qui échouent,
# application avec anyhow), compte les lignes de l'erreur écrite à la main et
# avec thiserror, et fait compiler les programmes de exemples/erreurs/refus.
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
    (cd "$exemples/erreurs" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p erreurs --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p erreurs)

echo
echo "== 1. Result ou panique"
lance panique deux
refus ignore

echo
echo "== 2. propager avec ?"
lance commandes
refus main_unite
refus sans_from

echo
echo "== 3. thiserror et anyhow"
echo "-- lignes non vides de ErreurCommande : à la main $(sed -n '/^pub enum ErreurCommande/,/^\/\/\/ Le reçu/p' "$exemples/erreurs/src/lib.rs" | grep -cv '^ *$\|^ *///'), avec thiserror $(sed -n '/#\[derive(Debug, thiserror::Error)\]/,/^    }/p' "$exemples/erreurs/src/lib.rs" | grep -cv '^ *$')"
echo "-- cargo test"; (cd "$exemples" && cargo test --locked -q -p erreurs 2>&1) | grep -E '^test result: ok. [1-9]'
lance application CAF-03 3 4000-0000
lance application FIL-10 dix 4970-1234
lance application FIL-10 10 4970-1234
lance application
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/resultat/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/propagation/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/bibliotheques/resultats.txt"
