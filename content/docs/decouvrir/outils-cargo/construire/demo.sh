#!/usr/bin/env bash
# Chapitre I.6 : Cargo et ses outils, sur l'espace de travail outils-cargo.
#   ./demo.sh
# Copie l'espace de travail exemples/outils-cargo dans un dossier temporaire
# (avec son Cargo.lock : mêmes versions de dépendances), puis :
#   1-3. construit en dev, release et distribution, mesure, recompile ;
#   4-6. relit un brouillon avec rustfmt, clippy et rustdoc, puis le corrige ;
#   7-9. fonctionnalité json, arbre des dépendances, espace de travail.
# Nécessite Rust (cargo, clippy, rustfmt) et l'accès à crates.io.
# La sortie est découpée en un resultats.txt par page du chapitre.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH" LC_ALL=C
page=$(cd "$(dirname "$0")/.." && pwd)
sources=$(cd "$(dirname "$0")/../../../../../exemples/outils-cargo" && pwd)
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
sortie="$tmp/sortie.txt"
espace="$tmp/outils-cargo"
mkdir -p "$espace"
cp -r "$sources"/{Cargo.toml,Cargo.lock,noyau,rapport} "$espace/"

# Les lignes « Compiling », comptées ; la ligne « Finished », gardée.
resume() { awk '/Compiling|Checking/ {n++} /Finished/ {sub(/^ +/, ""); print "   " n+0 (n > 1 ? " paquets compilés ou vérifiés" : " paquet compilé") " · " $0}'; }

{
cd "$espace"
echo "== $(cargo --version), $(nproc) fils, $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"

echo
echo "== 1. construire : check, dev, release, distribution (depuis zéro)"
cargo fetch --locked -q
for etape in "check" "build" "build --release" "build --profile distribution"; do
    cargo clean -q
    echo "-- cargo $etape"
    cargo $etape --locked 2>&1 | resume
done
cargo build --locked -q; cargo build --locked -q --release
echo "-- taille de rapport"
for profil in debug release distribution; do
    printf '   %-13s %6d Kio\n' "$profil" $(( $(stat -c %s target/$profil/rapport) / 1024 ))
done

echo
echo "== 2. exécuter : 2 000 000 commandes, 3 passages par profil"
./target/release/rapport 2>/dev/null
for profil in debug release distribution; do
    printf '   %-13s' "$profil"
    for i in 1 2 3; do ./target/$profil/rapport 2>&1 >/dev/null | sed 's/calcul : / /' | tr -d '\n'; done
    echo
done

echo
echo "== 3. recompiler après une modification"
touch rapport/src/main.rs
echo "-- rapport/src/main.rs modifié : cargo build"
cargo build --locked 2>&1 | resume
touch noyau/src/lib.rs
echo "-- noyau/src/lib.rs modifié : cargo build"
cargo build --locked 2>&1 | resume

echo
echo "== 4. le brouillon : cargo fmt --check"
cat "$sources/etapes/brouillon.rs" >> noyau/src/lib.rs
cargo build --locked -q && echo "(il compile)"
cargo fmt --check -- --color never 2>&1 || echo "(code de sortie : $?)"

echo
echo "== 5. cargo clippy"
cargo clippy --locked -q --color never 2>&1

echo
echo "== 6. cargo doc, puis le brouillon corrigé"
cargo doc --locked --no-deps --color never 2>&1 | grep -v '^ *\(Documenting\|Checking\|Compiling\)'
head -n -$(wc -l < "$sources/etapes/brouillon.rs") noyau/src/lib.rs > lib.rs && mv lib.rs noyau/src/lib.rs
cat "$sources/etapes/corrige.rs" >> noyau/src/lib.rs
echo "-- corrigé : cargo fmt --check, cargo clippy -- -D warnings, cargo doc, cargo test --doc"
cargo fmt --check && echo "   fmt : rien à reformater"
cargo clippy --locked -q -- -D warnings && echo "   clippy : aucun avertissement"
RUSTDOCFLAGS="-D warnings" cargo doc --locked -q --no-deps && echo "   doc : aucun avertissement"
cargo test --locked -q --doc -p noyau 2>&1 | grep 'test result'

echo
echo "== 7. une fonctionnalité optionnelle : json"
echo "-- cargo run -q --release -p rapport -- 1000 --json"
cargo run --locked -q --release -p rapport -- 1000 --json 2>&1 || echo "(code de sortie : $?)"
echo "-- cargo run -q --release -p rapport --features json -- 1000 --json"
cargo run --locked -q --release -p rapport --features json -- 1000 --json 2>/dev/null

echo
echo "== 8. cargo tree, sans puis avec json"
echo "-- cargo tree -p rapport"
cargo tree --locked -p rapport
echo "-- cargo tree -p rapport --features json"
cargo tree --locked -p rapport --features json

echo
echo "== 9. l'espace de travail"
echo "-- à la racine : $(ls | tr '\n' ' ')"
echo "-- dans noyau/ et rapport/ : $(ls noyau rapport | grep -v ':' | grep -v '^$' | sort -u | tr '\n' ' ')"
echo "-- Cargo.lock : $(grep -c '^\[\[package\]\]' Cargo.lock) paquets verrouillés, un seul fichier pour les deux paquets"
echo "-- cargo test --workspace"
cargo test --locked --workspace 2>&1 | grep -E '^(     Running|   Doc-tests|test result)' | sed 's#/[0-9a-f]\{16\}/#/…/#; s#-[0-9a-f]\{16\})#-…)#'
echo "-- cargo build -p noyau"
cargo clean -q
cargo build --locked -p noyau 2>&1 > /dev/null | grep Compiling | sed 's/^ *Compiling //; s/ (.*//' | sort | tr '\n' ' ' | sed 's/^/   compilés : /; s/ $/\n/'
} > "$sortie" 2>&1

sed -i "s#$tmp#~/projets#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 4; } > "$page/construire/resultats.txt"
{ echo "$entete"; echo; etape 4 7; } > "$page/qualite/resultats.txt"
{ echo "$entete"; echo; etape 7 99; } > "$page/espaces/resultats.txt"
