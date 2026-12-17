#!/usr/bin/env bash
# Chapitre II.1 : variables, mutabilité et types.
#   ./demo.sh
# Compile et lance les programmes de exemples/variables, fait compiler les
# programmes refusés de exemples/variables/refus, et mesure le coût des
# contrôles de débordement (overflow-checks) en release, sur une boucle et sur
# le programme rapport du chapitre I.6. Nécessite Rust (cargo, rustc).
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
    (cd "$exemples/variables" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() { # profil, programme
    local p=(); [ "$1" = release ] && p=(--release)
    (cd "$exemples" && cargo run --locked -q "${p[@]}" -p variables --bin "$2" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(nproc) fils, $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q -p variables && cargo build --locked -q --release -p variables)

echo
echo "== 1. liaisons : immuables, mut, masquage, const"
echo "-- cargo run --bin fiche"
lance dev fiche
refus immuable

echo
echo "== 2. types : inférence, tailles, conversions"
refus inference
echo "-- cargo run --bin conversions"
lance dev conversions
refus litteral

echo
echo "== 3. débordement : dev, release, à la compilation"
echo "-- cargo run --bin stock (profil dev)"
lance dev stock
echo "-- cargo run --release --bin stock"
lance release stock
refus constant

echo
echo "== 4. le coût des contrôles en release"
echo "-- cout : boucle de 100 000 000 additions"
for i in 1 2 3; do
    printf '   sans contrôle : '; lance release cout
    printf '   avec contrôle : '; CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true lance release cout
done
echo "-- rapport (chapitre I.6) : 2 000 000 commandes"
for i in 1 2 3; do
    for c in false true; do
        printf '   %s : ' "$([ $c = true ] && echo "avec contrôle" || echo "sans contrôle")"
        (cd "$exemples/outils-cargo" && CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=$c \
            cargo run --locked -q --release -p rapport 2>&1 >/dev/null)
    done
done
} > "$sortie"

# Le numéro du fil d'exécution change à chaque panique.
sed -i "s#$tmp#~/tmp#g; s#thread 'main' ([0-9]*)#thread 'main' (…)#" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/liaisons/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/types/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/debordement/resultats.txt"
