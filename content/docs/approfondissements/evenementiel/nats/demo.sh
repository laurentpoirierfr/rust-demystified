#!/usr/bin/env bash
# Chapitre V.12 : architecture événementielle, une saga de commande sur NATS.
#   ./demo.sh
# Démarre NATS 2.12 avec JetStream dans un conteneur jetable (port 54222), puis
# lance les programmes de exemples/evenementiel : garanties de livraison, saga
# chorégraphiée entre trois services, consommateur naïf et idempotent.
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
    (cd "$exemples/evenementiel" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p evenementiel --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p evenementiel)

echo
echo "== 1. NATS et JetStream"
moteur=$(command -v podman || command -v docker); export NATS=nats://127.0.0.1:54222; nats() { "$moteur" rm -f v12-nats >/dev/null 2>&1; "$moteur" run -d --rm --name v12-nats -p 54222:4222 docker.io/library/nats:2.12-alpine -js >/dev/null; sleep 1; }; nats; echo "-- NATS $("$moteur" exec v12-nats nats-server --version | sed "s/nats-server: //"), JetStream activé"
lance livraison

echo
echo "== 2. une saga chorégraphiée"
lance saga

echo
echo "== 3. au moins une fois, donc idempotent"
lance idempotence
"$moteur" rm -f v12-nats >/dev/null
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/nats/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/saga/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/idempotence/resultats.txt"
