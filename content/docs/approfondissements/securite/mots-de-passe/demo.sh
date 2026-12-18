#!/usr/bin/env bash
# Chapitre V.6 : sécurité.
#   ./demo.sh
# Lance les programmes de exemples/securite en mode release : empreintes de mots
# de passe (SHA-256 et Argon2id) et secrets, jetons JWT d'un fournisseur d'identité
# simulé et leurs attaques, TLS avec rustls, puis cargo audit sur un projet qui
# épingle une version vulnérable et sur les exemples du livre. Nécessite cargo,
# cargo-audit (cargo install cargo-audit) et un accès au réseau.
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
    (cd "$exemples/securite" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p securite --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p securite)

echo
echo "== 1. mots de passe et secrets"
lance mots_de_passe

echo
echo "== 2. des jetons signés"
lance jetons

echo
echo "== 3. TLS et dépendances"
lance tls
(cd "$tmp" && cargo new -q --vcs none vieux && cd vieux && echo 'smallvec = "=1.6.0"' >> Cargo.toml && cargo generate-lockfile -q && echo "-- cargo audit, sur un projet qui épingle smallvec 1.6.0" && (cargo audit 2>&1 || true) | grep -v -e "Fetching" -e "Updating" | sed "s/^/   /")
echo "-- cargo audit, sur les exemples du livre"; (cd "$exemples" && cargo audit 2>&1 || true) | grep -v -e "Fetching" -e "Updating" | sed "s/^/   /"; echo "-- cargo tree -i chrono"; (cd "$exemples" && cargo tree --locked -i chrono 2>&1 | head -1 | sed "s/^/   /")
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g; s#verification time [0-9]+ \(UNIX\)#verification time … (UNIX)#g; s#\([0-9]+ seconds ago\)#(… seconds ago)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/mots-de-passe/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/jetons/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/tls-audit/resultats.txt"
