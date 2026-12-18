#!/usr/bin/env bash
# Chapitre V.7 : observabilité avec OpenTelemetry.
#   ./demo.sh
# Démarre Jaeger 2.23 dans un conteneur jetable (OTLP sur le port 54318, requêtes
# sur 56686), lance les services stock et vitrine de exemples/observabilite
# (ports 18080 et 18081), envoie des requêtes, puis lit les traces dans Jaeger, les
# métriques sur /metrics et les journaux JSON. Nécessite cargo, curl et Podman ou Docker.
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
    (cd "$exemples/observabilite" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p observabilite --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p observabilite)

echo
echo "== 1. une trace, deux services"
moteur=$(command -v podman || command -v docker); export OTLP=http://127.0.0.1:54318 JAEGER=http://127.0.0.1:56686; jaeger() { "$moteur" rm -f v7-jaeger >/dev/null 2>&1; "$moteur" run -d --rm --name v7-jaeger -p 54318:4318 -p 56686:16686 docker.io/jaegertracing/jaeger:2.23.0 >/dev/null; for i in $(seq 1 40); do curl -s -o /dev/null http://127.0.0.1:56686/api/v3/services && break; sleep 0.5; done; }; demarrer() { "$CARGO_TARGET_DIR/debug/stock" > "$tmp/stock.log" 2>&1 & pid_stock=$!; "$CARGO_TARGET_DIR/debug/vitrine" > "$tmp/vitrine.log" 2>&1 & pid_vitrine=$!; for i in $(seq 1 40); do curl -s -o /dev/null http://127.0.0.1:18080/metrics && curl -s -o /dev/null http://127.0.0.1:18081/metrics && break; sleep 0.25; done; }; arreter() { kill -INT $pid_stock $pid_vitrine; wait $pid_stock $pid_vitrine 2>/dev/null || true; sleep 2; }; fiche() { echo "-- curl /fiche/$1"; curl -s -w " [%{http_code}]\n" "http://127.0.0.1:18080/fiche/$1" | sed "s/^/   /"; }
jaeger; demarrer; fiche CAF-0042; fiche THE-0001; fiche "FIL-0007?lent"; arreter; cp "$tmp/vitrine.log" "$tmp/vitrine1.log"; cp "$tmp/stock.log" "$tmp/stock1.log"
echo "-- traces vitrine"; "$CARGO_TARGET_DIR/debug/traces" vitrine
echo "-- sans propagation de traceparent (PROPAGER=non), sur un Jaeger neuf"; jaeger; export PROPAGER=non; demarrer; fiche CAF-0042; arreter; unset PROPAGER; echo "-- traces vitrine"; "$CARGO_TARGET_DIR/debug/traces" vitrine; echo "-- traces stock"; "$CARGO_TARGET_DIR/debug/traces" stock

echo
echo "== 2. des métriques"
demarrer; for r in CAF-0042 CAF-0042 FIL-0007 THE-0001; do curl -s -o /dev/null "http://127.0.0.1:18080/fiche/$r"; done; echo "-- 4 requêtes, puis curl /metrics (vitrine)"; curl -s http://127.0.0.1:18080/metrics | grep -E "^http_(requetes_total|duree_secondes_(bucket\{.*le=\"(0.025|0.05)\"|count))" | sed "s/^/   /"; arreter
for mode in route chemin; do export ETIQUETTE=$mode; demarrer; for i in $(seq 1000 1199); do curl -s -o /dev/null "http://127.0.0.1:18080/fiche/REF-$i"; done; n=$(curl -s http://127.0.0.1:18080/metrics | grep -c "^http_"); echo "-- 200 références différentes, étiquette « $mode » : $n séries temporelles"; arreter; done; unset ETIQUETTE

echo
echo "== 3. des journaux reliés aux traces"
echo "-- journal de vitrine, une ligne JSON"; sed -n "2p" "$tmp/vitrine1.log" | sed "s/^/   /"; id=$(grep "produit sans stock" "$tmp/vitrine1.log" | sed -E "s/.*\"trace_id\":\"([0-9a-f]+)\".*/\1/"); echo "-- grep $id dans les journaux des deux services"; grep -h "$id" "$tmp/vitrine1.log" "$tmp/stock1.log" | sed -E "s/.*\"level\":\"([A-Z]+)\",\"message\":\"([^\"]*)\".*\"http.route\":\"([^\"]*)\".*/   \1  \2  (\3)/"
jaeger; for m in avec sans; do echo "-- courte $m"; "$CARGO_TARGET_DIR/debug/courte" $m > /dev/null; done; sleep 2; echo "-- services connus de Jaeger : $(curl -s http://127.0.0.1:56686/api/v3/services)"; "$moteur" rm -f v7-jaeger >/dev/null
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/traces/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/metriques/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/journaux/resultats.txt"
