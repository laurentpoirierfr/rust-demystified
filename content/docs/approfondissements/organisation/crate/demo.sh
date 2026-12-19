#!/usr/bin/env bash
# Chapitre V.17 : organiser un projet.
#   ./demo.sh
# La même boutique en une crate (organisation/monolithe) et en espace de travail
# (organisation/espace) : cibles découvertes par Cargo, API publique, temps de
# compilation depuis zéro et après une modification, lints et métadonnées héritées,
# règle d'architecture vérifiée par cargo xtask. Travaille sur une copie dans un
# dossier temporaire. Nécessite cargo, jq et bc.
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
    (cd "$exemples/None" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p None --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"

echo
echo "== 1. une crate"
o="$tmp/org"; [ -d "$o" ] || { cp -r "$exemples/organisation" "$o"; rm -rf "$o"/monolithe/target "$o"/espace/target; }; echo "-- organisation/monolithe : les fichiers"; (cd "$o/monolithe" && find . -path ./target -prune -o -type f -print | grep -v "Cargo.lock\|.gitignore" | sort | sed "s#^\./#   #")
o="$tmp/org"; [ -d "$o" ] || { cp -r "$exemples/organisation" "$o"; rm -rf "$o"/monolithe/target "$o"/espace/target; }; echo "-- cargo metadata : les cibles que Cargo a trouvées seul"; (cd "$o/monolithe" && cargo metadata --format-version 1 --no-deps | jq -r '.packages[0].targets[] | "\(.kind[0])\t\(.name)\t\(.src_path)"' | sed "s#$o/monolithe/##" | awk -F"\t" '{printf "   %-8s %-10s %s\n", $1, $2, $3}')
o="$tmp/org"; [ -d "$o" ] || { cp -r "$exemples/organisation" "$o"; rm -rf "$o"/monolithe/target "$o"/espace/target; }; echo "-- un test d’intégration qui touche un module privé"; printf "#[test]\nfn interdit() {\n    let _ = boutique::panier::Panier::default();\n}\n" > "$o/monolithe/tests/interdit.rs"; (cd "$o/monolithe" && CARGO_TARGET_DIR="$tmp/t-refus" cargo test --no-run 2>&1 | grep -E "^error\[|^ *--> |^note: the module" | sed "s/^/   /" || true); rm "$o/monolithe/tests/interdit.rs"

echo
echo "== 2. un espace de travail"
o="$tmp/org"; [ -d "$o" ] || { cp -r "$exemples/organisation" "$o"; rm -rf "$o"/monolithe/target "$o"/espace/target; }; echo "-- organisation/espace : les fichiers"; (cd "$o/espace" && find . -path ./target -prune -o -type f -print | grep -v "Cargo.lock\|.gitignore" | sort | sed "s#^\./#   #")
o="$tmp/org"; [ -d "$o" ] || { cp -r "$exemples/organisation" "$o"; rm -rf "$o"/monolithe/target "$o"/espace/target; }; echo "-- paquets compilés (dépendances normales, sans doublon)"; for c in "monolithe boutique" "espace boutique-domaine" "espace boutique-api"; do set -- $c; n=$(cd "$o/$1" && cargo tree --locked -e normal --prefix none -p "$2" | sed "s/ (\*)//" | sort -u | wc -l); printf "   %-18s %3d\n" "$2" "$n"; done
o="$tmp/org"; [ -d "$o" ] || { cp -r "$exemples/organisation" "$o"; rm -rf "$o"/monolithe/target "$o"/espace/target; }; chrono() { local t0 t1; t0=$(date +%s.%N); "$@" >/dev/null 2>&1; t1=$(date +%s.%N); LC_NUMERIC=C printf "%.1f s" "$(echo "$t1 - $t0" | bc)"; }; echo "-- tester le domaine, depuis zéro"; echo "   monolithe : cargo test --lib                  $(cd "$o/monolithe" && CARGO_TARGET_DIR="$tmp/t-mono" chrono cargo test --locked --lib)"; echo "   espace    : cargo test -p boutique-domaine    $(cd "$o/espace" && CARGO_TARGET_DIR="$tmp/t-dom" chrono cargo test --locked -p boutique-domaine)"
o="$tmp/org"; [ -d "$o" ] || { cp -r "$exemples/organisation" "$o"; rm -rf "$o"/monolithe/target "$o"/espace/target; }; recompile() { local t0 t1 noms; t0=$(date +%s.%N); noms=$(cargo build --locked 2>&1 | grep -oE "Compiling [a-z_-]+" | cut -d" " -f2 | tr "\n" " "); t1=$(date +%s.%N); LC_NUMERIC=C printf "%.1f s, recompilé : %s" "$(echo "$t1 - $t0" | bc)" "$noms"; }; (cd "$o/monolithe" && CARGO_TARGET_DIR="$tmp/t-mono" cargo build --locked -q); (cd "$o/espace" && CARGO_TARGET_DIR="$tmp/t-esp" cargo build --locked -q); echo "-- après une modification du service HTTP"; touch "$o/monolithe/src/api.rs" "$o/espace/crates/boutique-api/src/lib.rs"; echo "   monolithe : $(cd "$o/monolithe" && CARGO_TARGET_DIR="$tmp/t-mono" recompile)"; echo "   espace    : $(cd "$o/espace" && CARGO_TARGET_DIR="$tmp/t-esp" recompile)"; echo "-- après une modification du panier"; touch "$o/monolithe/src/panier.rs" "$o/espace/crates/boutique-domaine/src/panier.rs"; echo "   monolithe : $(cd "$o/monolithe" && CARGO_TARGET_DIR="$tmp/t-mono" recompile)"; echo "   espace    : $(cd "$o/espace" && CARGO_TARGET_DIR="$tmp/t-esp" recompile)"

echo
echo "== 3. les conventions"
o="$tmp/org"; [ -d "$o" ] || { cp -r "$exemples/organisation" "$o"; rm -rf "$o"/monolithe/target "$o"/espace/target; }; echo "-- ce que chaque paquet hérite de l’espace"; (cd "$o/espace" && cargo metadata --format-version 1 --no-deps | jq -r '.packages[] | "\(.name)\t\(.version)\t\(.edition)\t\(.rust_version)\t\(.license)"' | sort | awk -F"\t" '{printf "   %-18s %s  édition %s  rust %s  %s\n", $1, $2, $3, $4, $5}')
o="$tmp/org"; [ -d "$o" ] || { cp -r "$exemples/organisation" "$o"; rm -rf "$o"/monolithe/target "$o"/espace/target; }; echo "-- [workspace.lints] : du code unsafe dans le domaine"; d="$o/espace/crates/boutique-domaine/src/lib.rs"; cp "$d" "$tmp/lib.rs"; printf "\n/// Lit un octet.\npub fn lire(p: *const u8) -> u8 {\n    unsafe { *p }\n}\n" >> "$d"; (cd "$o/espace" && CARGO_TARGET_DIR="$tmp/t-esp" cargo build --locked -p boutique-domaine 2>&1 | grep -E "^error|^ *= note:" | sed "s/^ *//; s/^/   /" || true); cp "$tmp/lib.rs" "$d"
o="$tmp/org"; [ -d "$o" ] || { cp -r "$exemples/organisation" "$o"; rm -rf "$o"/monolithe/target "$o"/espace/target; }; echo "-- cargo xtask architecture"; (cd "$o/espace" && CARGO_TARGET_DIR="$tmp/t-esp" cargo xtask architecture)
o="$tmp/org"; [ -d "$o" ] || { cp -r "$exemples/organisation" "$o"; rm -rf "$o"/monolithe/target "$o"/espace/target; }; echo "-- quelqu’un ajoute tokio au domaine"; c="$o/espace/crates/boutique-domaine/Cargo.toml"; cp "$c" "$tmp/Cargo.toml"; printf "tokio.workspace = true\n" >> "$c"; sed -i "/^tokio.workspace/d; /^serde.workspace/a tokio.workspace = true" "$c"; (cd "$o/espace" && CARGO_TARGET_DIR="$tmp/t-esp" cargo xtask architecture; echo "   code de sortie : $?") || true; cp "$tmp/Cargo.toml" "$c"
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/crate/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/espace/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/conventions/resultats.txt"
