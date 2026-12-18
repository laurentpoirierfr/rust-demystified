#!/usr/bin/env bash
# Chapitre V.5 : architecture hexagonale.
#   ./demo.sh
# Montre les dépendances du domaine et des adaptateurs de exemples/hexagonale,
# le refus du compilateur quand le domaine veut utiliser sqlx, puis joue le même
# scénario HTTP avec les adaptateurs en mémoire et PostgreSQL 18 (conteneur jetable,
# port 55441), et lance les tests de contrat, y compris contre un faux naïf.
# Nécessite cargo et Podman ou Docker.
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
    (cd "$exemples/hexa-service" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p hexa-service --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p hexa-service)

echo
echo "== 1. un domaine sans dépendance"
echo "-- cargo tree -p hexa-domaine"; (cd "$exemples" && cargo tree --locked -p hexa-domaine -e normal | sed "s#(.*)##; s/ *$//; s/^/   /"); echo "-- cargo tree -p hexa-service --depth 1"; (cd "$exemples" && cargo tree --locked -p hexa-service -e normal --depth 1 | sed "s#(.*)##; s/ *$//; s/^/   /"); echo "   crates en tout sous hexa-service : $(cd "$exemples" && cargo tree --locked -p hexa-service -e normal --prefix none | sed "s/ (\*)//" | sort -u | wc -l)"
echo "-- cargo build -p hexa-domaine --example fuite"; (cd "$exemples" && cargo build --locked -q -p hexa-domaine --features demonstrations --example fuite 2>&1 || true) | grep -v -e "^For more" -e "^error: could not compile"
echo "-- cargo test -p hexa-domaine"; (cd "$exemples" && cargo test --locked -p hexa-domaine -- --test-threads=1 2>&1) | grep -E "^test [a-z0-9_]+ \.\.\. " | sed "s/^/   /"

echo
echo "== 2. deux jeux d'adaptateurs"
moteur=$(command -v podman || command -v docker); "$moteur" rm -f v5-pg >/dev/null 2>&1; "$moteur" run -d --rm --name v5-pg -e POSTGRES_PASSWORD=postgres -p 55441:5432 docker.io/library/postgres:18-alpine >/dev/null; for i in $(seq 1 30); do "$moteur" exec v5-pg pg_isready -q -h 127.0.0.1 -U postgres 2>/dev/null && break; sleep 0.5; done; sleep 1
lance scenario memoire
echo "-- DATABASE_URL=…/postgres cargo run --bin scenario -- postgres"; DATABASE_URL=postgres://postgres:postgres@127.0.0.1:55441/postgres "$CARGO_TARGET_DIR/debug/scenario" postgres | tee "$tmp/p.txt"; "$CARGO_TARGET_DIR/debug/scenario" memoire > "$tmp/m.txt"; echo "-- les deux sorties, sans leur première ligne"; if diff -q <(tail -n +2 "$tmp/m.txt") <(tail -n +2 "$tmp/p.txt") >/dev/null; then echo "   identiques : $(tail -n +2 "$tmp/m.txt" | wc -l) lignes sur $(tail -n +2 "$tmp/m.txt" | wc -l)"; else diff <(tail -n +2 "$tmp/m.txt") <(tail -n +2 "$tmp/p.txt"); fi

echo
echo "== 3. les tests de contrat"
echo "-- DATABASE_URL=…/postgres cargo test -p hexa-service -- --include-ignored"; (cd "$exemples" && DATABASE_URL=postgres://postgres:postgres@127.0.0.1:55441/postgres cargo test --locked -p hexa-service -- --include-ignored --test-threads=1 2>&1) | grep -E "^test [a-z0-9_]+ \.\.\. " | sed "s/^/   /"; "$moteur" rm -f v5-pg >/dev/null
echo "-- cargo test -p hexa-service --features faux-naif"; (cd "$exemples" && cargo test --locked -p hexa-service --features faux-naif -- --test-threads=1 2>&1 || true) | grep -E "^test [a-z0-9_]+ \.\.\. |panicked|^réserver" | sed "s/^/   /"
echo "-- cargo run --features faux-naif --bin scenario -- memoire"; (cd "$exemples" && cargo run --locked -q -p hexa-service --features faux-naif --bin scenario -- memoire 2>&1)
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g; s#_sqlx_test_[A-Za-z0-9_-]+#_sqlx_test_…#g; s#finished in [0-9.]+s#finished in …s#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/domaine/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/adaptateurs/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/tests/resultats.txt"
