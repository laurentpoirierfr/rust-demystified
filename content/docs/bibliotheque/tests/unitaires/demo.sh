#!/usr/bin/env bash
# Chapitre III.8 : les tests.
#   ./demo.sh
# Lance les tests de exemples/tests-boutique : tests unitaires en table et
# doctests ; propriétés vérifiées par proptest, y compris les deux tests qui
# montrent l'échec de la version naïve ; deux tests sur un PostgreSQL 18 lancé
# par testcontainers ; un banc d'essai criterion.
# Nécessite Rust (cargo), et Docker ou Podman (socket de Podman utilisé s'il existe).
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
    (cd "$exemples/tests-boutique" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p tests-boutique --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q -p tests-boutique)

echo
echo "== 1. tests unitaires et doctests"
cd "$exemples"; echo '-- cargo test --lib -- --test-threads=1'; cargo test --locked -p tests-boutique --lib -- --test-threads=1 2>/dev/null | grep -v '^$'; echo '-- cargo test --doc'; cargo test --locked -p tests-boutique --doc 2>/dev/null | grep -v '^$'

echo
echo "== 2. propriétés avec proptest"
cd "$exemples"; echo '-- cargo test --test proprietes -- --test-threads=1'; cargo test --locked -p tests-boutique --test proprietes -- --test-threads=1 2>/dev/null | grep -v '^$'
cd "$exemples"; for m in '' --release; do echo "-- cargo test $m --test proprietes -- --ignored --test-threads=1"; (cargo test --locked $m -p tests-boutique --test proprietes -- --ignored --test-threads=1 2>&1 | grep -v '^$' | grep -v 'Compiling\|Finished\|Running\|attempt to .* with overflow$\|panicked at tests-boutique/src\|RUST_BACKTRACE\|^error: test failed') || true; done

echo
echo "== 3. une vraie base, et un banc d'essai"
cd "$exemples"; if [ -z "${DOCKER_HOST:-}" ] && [ -S "${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/podman/podman.sock" ]; then export DOCKER_HOST=unix://${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/podman/podman.sock; fi; echo '-- cargo test --test stock_postgres -- --ignored --nocapture --test-threads=1'; cargo test --locked -p tests-boutique --test stock_postgres -- --ignored --nocapture --test-threads=1 2>/dev/null | grep -v '^$'
cd "$exemples"; echo '-- cargo bench --bench total'; cargo bench --locked -q -p tests-boutique --bench total -- --warm-up-time 1 --measurement-time 3 --noplot 2>/dev/null | grep -v '^$'
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g; s#finished in [0-9.]+s#finished in …s#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/unitaires/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/proprietes/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/integration/resultats.txt"
