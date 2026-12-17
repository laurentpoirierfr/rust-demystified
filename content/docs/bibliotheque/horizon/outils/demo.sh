#!/usr/bin/env bash
# Chapitre III.9 : tour d'horizon.
#   ./demo.sh
# Lance les programmes de exemples/horizon : un outil en ligne de commande avec
# clap et des identifiants uuid ; des expressions régulières avec regex, comparées
# au moteur re de Python ; sqlx sur un PostgreSQL 18 jetable (port 55439) ;
# des données tirées avec rand et traitées en parallèle avec rayon.
# Nécessite Rust (cargo), python3, et Podman ou Docker.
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
    (cd "$exemples/horizon" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --release --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q --release -p horizon --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q --release -p horizon)

echo
echo "== 1. clap, uuid et regex"
lance boutique --help
lance boutique importer --help
lance boutique -vv importer catalogue.csv --essai
lance boutique imprter catalogue.csv
lance boutique importer
lance boutique importer catalogue.csv --format xml
lance boutique identifiants -n 500
lance boutique identifiants -n 5 --graine 7
lance boutique identifiants -n 5 --graine 7 --v7
lance motifs
echo '-- python3 : re.match(r"(a+)+$", "a" * n + "b")'; for n in 18 20 22 24; do python3 -I -c "import re,time; t=time.perf_counter(); r=re.match(r'(a+)+\$', 'a'*$n+'b'); print(f'   {$n:>3} « a » + b : {r} en {(time.perf_counter()-t)*1000:6.0f} ms')"; done

echo
echo "== 2. sqlx et PostgreSQL"
moteur=$(command -v podman || command -v docker); $moteur rm -f horizon-pg >/dev/null 2>&1; $moteur run -d --rm --name horizon-pg -e POSTGRES_PASSWORD=postgres -p 55439:5432 docker.io/library/postgres:18-alpine >/dev/null; for i in $(seq 1 30); do $moteur exec horizon-pg pg_isready -q -h 127.0.0.1 -U postgres 2>/dev/null && break; sleep 0.5; done; echo "-- PostgreSQL $($moteur exec horizon-pg postgres -V | awk '{print $3}') dans un conteneur, port 55439"; echo '-- cargo run --release --bin stock_sqlx'; DATABASE_URL=postgres://postgres:postgres@127.0.0.1:55439/postgres "$CARGO_TARGET_DIR/release/stock_sqlx" || echo "(code de sortie : $?)"; $moteur rm -f horizon-pg >/dev/null

echo
echo "== 3. rand et rayon"
lance parallele
lance parallele
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/outils/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/base/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/parallele/resultats.txt"
