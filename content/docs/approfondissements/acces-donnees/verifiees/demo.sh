#!/usr/bin/env bash
# Chapitre V.4 : accès aux données.
#   ./demo.sh
# Démarre PostgreSQL 18 dans un conteneur jetable (port 55440), y applique les
# migrations de exemples/acces-donnees, compile des requêtes refusées par les macros
# de sqlx, compile hors ligne avec le cache .sqlx, applique et modifie des
# migrations, puis lance les tests #[sqlx::test]. Nécessite cargo et Podman ou Docker.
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
    (cd "$exemples/acces-donnees" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p acces-donnees --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p acces-donnees)

echo
echo "== 1. des requêtes vérifiées à la compilation"
moteur=$(command -v podman || command -v docker); podman() { "$moteur" "$@"; }; podman rm -f v4-pg >/dev/null 2>&1; podman run -d --rm --name v4-pg -e POSTGRES_PASSWORD=postgres -p 55440:5432 docker.io/library/postgres:18-alpine >/dev/null; for i in $(seq 1 30); do podman exec v4-pg pg_isready -q -h 127.0.0.1 -U postgres 2>/dev/null && break; sleep 0.5; done; sleep 1; echo "-- PostgreSQL $(podman exec v4-pg postgres -V | awk '{print $3}') dans un conteneur, port 55440"; podman exec -i v4-pg psql -q -v ON_ERROR_STOP=1 -U postgres -c "create database dev" -c "create database boutique" -c "create database migr"; echo "-- psql -d dev < migrations/*.sql  (la base de développement, contre laquelle on compile)"; for f in "$exemples"/acces-donnees/migrations/*.sql; do podman exec -i v4-pg psql -q -v ON_ERROR_STOP=1 -U postgres -d dev < "$f"; done; echo "   $(ls "$exemples"/acces-donnees/migrations | wc -l) migrations appliquées"
echo "-- DATABASE_URL=…/dev cargo build --example colonne_inconnue"; (cd "$exemples" && DATABASE_URL=postgres://postgres:postgres@127.0.0.1:55440/dev cargo build --locked -q -p acces-donnees --features demonstrations --example colonne_inconnue 2>&1 || true) | grep -v -e "this error originates" -e "^ *= help: .i32. implements" -e "^ *From<" -e "and [0-9]* others" -e "^For more information" -e "^error: could not compile" | cat -s
echo "-- DATABASE_URL=…/dev cargo build --example mauvais_type"; (cd "$exemples" && DATABASE_URL=postgres://postgres:postgres@127.0.0.1:55440/dev cargo build --locked -q -p acces-donnees --features demonstrations --example mauvais_type 2>&1 || true) | grep -v -e "this error originates" -e "^ *= help: .i32. implements" -e "^ *From<" -e "and [0-9]* others" -e "^For more information" -e "^error: could not compile" | cat -s
echo "-- DATABASE_URL=…/dev cargo build --example colonne_nullable"; (cd "$exemples" && DATABASE_URL=postgres://postgres:postgres@127.0.0.1:55440/dev cargo build --locked -q -p acces-donnees --features demonstrations --example colonne_nullable 2>&1 || true) | grep -v -e "this error originates" -e "^ *= help: .i32. implements" -e "^ *From<" -e "and [0-9]* others" -e "^For more information" -e "^error: could not compile" | cat -s
echo "-- DATABASE_URL=…/dev cargo build --example somme_numeric"; (cd "$exemples" && DATABASE_URL=postgres://postgres:postgres@127.0.0.1:55440/dev cargo build --locked -q -p acces-donnees --features demonstrations --example somme_numeric 2>&1 || true) | grep -v -e "this error originates" -e "^ *= help: .i32. implements" -e "^ *From<" -e "and [0-9]* others" -e "^For more information" -e "^error: could not compile" | cat -s
echo "-- le cache hors ligne : $(ls "$exemples"/acces-donnees/.sqlx | wc -l) requêtes dans .sqlx"; echo "-- SQLX_OFFLINE=true cargo build  (sans base)"; (cd "$exemples" && SQLX_OFFLINE=true cargo build --locked -q -p acces-donnees 2>&1) && echo "   ok"; echo "-- SQLX_OFFLINE=true cargo build --example colonne_inconnue"; (cd "$exemples" && SQLX_OFFLINE=true cargo build --locked -q -p acces-donnees --features demonstrations --example colonne_inconnue 2>&1 || true) | grep "^error: .SQLX" | head -1
echo "-- la base de développement change : alter table produit rename column nom to libelle"; podman exec -i v4-pg psql -q -v ON_ERROR_STOP=1 -U postgres -d dev -c "alter table produit rename column nom to libelle"; echo "-- DATABASE_URL=…/dev cargo build"; (cd "$exemples" && touch acces-donnees/src/lib.rs && DATABASE_URL=postgres://postgres:postgres@127.0.0.1:55440/dev cargo build --locked -q -p acces-donnees 2>&1 || true) | grep -E "^error" | sort | uniq -c; echo "-- SQLX_OFFLINE=true cargo build"; (cd "$exemples" && touch acces-donnees/src/lib.rs && SQLX_OFFLINE=true cargo build --locked -q -p acces-donnees 2>&1) && echo "   ok : le cache décrit encore l'ancien schéma"; podman exec -i v4-pg psql -q -v ON_ERROR_STOP=1 -U postgres -d dev -c "alter table produit rename column libelle to nom"

echo
echo "== 2. les migrations"
echo "-- catalogue, sur une base vierge (migrations incluses par sqlx::migrate!)"; DATABASE_URL=postgres://postgres:postgres@127.0.0.1:55440/boutique "$CARGO_TARGET_DIR/debug/catalogue"
m="$tmp/migrations"; cp -r "$exemples/acces-donnees/migrations" "$m"; migrer() { DATABASE_URL=postgres://postgres:postgres@127.0.0.1:55440/migr "$CARGO_TARGET_DIR/debug/migrer" "$m"; }; echo "-- migrer : premier passage"; migrer; podman exec -i v4-pg psql -q -v ON_ERROR_STOP=1 -U postgres -d migr -c "insert into produit (reference, nom, prix_centimes) values ('CAF-0042', 'Moulin', 3490)"; printf "%s\n" "-- Les produits se cherchent par nom." "create index produit_nom on produit (nom);" > "$m/20261201000004_index_nom.sql"; echo "-- une nouvelle migration : 20261201000004_index_nom.sql"; migrer; echo "-- on corrige une faute dans un commentaire de 20261201000002_commande.sql"; cp "$m/20261201000002_commande.sql" "$tmp/c.sql"; sed -i "s/^-- Les commandes/-- Les commandes passées/" "$m/20261201000002_commande.sql"; migrer; cp "$tmp/c.sql" "$m/20261201000002_commande.sql"; printf "%s\n" "-- Toute description devient obligatoire." "alter table produit alter column description set not null;" > "$m/20261201000005_description_obligatoire.sql"; echo "-- une migration qui échoue : 20261201000005_description_obligatoire.sql"; migrer; echo "-- le schéma après l'échec : description est-elle encore facultative ?"; podman exec -i v4-pg psql -q -v ON_ERROR_STOP=1 -U postgres -d migr -At -c "select column_name || ' : nullable = ' || is_nullable from information_schema.columns where table_name = 'produit' and column_name = 'description'" | sed "s/^/   /"

echo
echo "== 3. une base par test"
echo "-- SQLX_OFFLINE=true DATABASE_URL=…/postgres cargo test -- --ignored --nocapture"; (cd "$exemples" && SQLX_OFFLINE=true DATABASE_URL=postgres://postgres:postgres@127.0.0.1:55440/postgres cargo test --locked -q -p acces-donnees -- --ignored --nocapture 2>&1) > "$tmp/tests.txt" || true; grep " : base " "$tmp/tests.txt" | sort | sed "s/^/   /"; grep -E "^test result: .* [1-9][0-9]* passed|FAILED|panicked" "$tmp/tests.txt" | sed "s/^/   /"; echo "-- bases de test restantes : $(podman exec -i v4-pg psql -q -v ON_ERROR_STOP=1 -U postgres -At -c "select count(*) from pg_database where datname like '_sqlx_test%'")"; "$moteur" rm -f v4-pg >/dev/null
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g; s#_sqlx_test_[A-Za-z0-9_-]+#_sqlx_test_…#g; s#finished in [0-9.]+s#finished in …s#g; s#at line [0-9]+#at line …#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/verifiees/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/migrations/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/tests/resultats.txt"
