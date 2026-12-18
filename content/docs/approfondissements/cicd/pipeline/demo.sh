#!/usr/bin/env bash
# Chapitre V.13 : CI/CD, compilation croisée et images.
#   ./demo.sh
# Mesure la compilation à froid, à chaud et incrémentale du service cicd,
# applique deux politiques cargo-deny au workspace des exemples, compile le service
# pour trois cibles (dont ARM64 avec rust-lld), puis construit et lance deux images
# de conteneur. Nécessite cargo, jq, cargo-deny, les cibles x86_64-unknown-linux-musl
# et aarch64-unknown-linux-musl (rustup target add), Podman ou Docker, et le réseau.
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
    (cd "$exemples/cicd" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p cicd --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version), $(sed -n 's/^model name\s*: //p' /proc/cpuinfo | head -1)"
(cd "$exemples" && cargo build --locked -q -p cicd)

echo
echo "== 1. le coût d'une compilation"
mesure() { local d=$(date +%s.%N); (cd "$exemples" && CARGO_TARGET_DIR="$tmp/froid" cargo build --locked -q -p cicd); echo "   $1 : $(echo "$(date +%s.%N) - $d" | bc | xargs printf "%.1f") s"; }; echo "-- cargo build -p cicd (axum et tokio, $(cd "$exemples" && cargo tree --locked -p cicd -e normal --prefix none | sort -u | wc -l) crates)"; mesure "à froid, target/ vide        "; mesure "à chaud, sans modification   "; touch "$exemples/cicd/src/main.rs"; mesure "après modification de main.rs"

echo
echo "== 2. la politique des dépendances"
echo "-- cargo deny check, première politique (cicd/deny-premier.toml)"; (cd "$exemples" && cargo deny --color never --format json --config cicd/deny-premier.toml check 2> "$tmp/deny.json") || echo "   (code de sortie : $?)"; jq -r 'select(.type=="diagnostic") | .fields | select(.severity=="error") | "   \(.code) : \(.graphs[0].Krate.name) \(.graphs[0].Krate.version), \(.message)"' "$tmp/deny.json" | sort; jq -r 'select(.type=="diagnostic") | .fields | select(.severity=="warning") | .code' "$tmp/deny.json" | sort | uniq -c | sed "s/^ */   avertissements /"; jq -r 'select(.type=="summary") | .fields | to_entries | map("\(.key) \(if .value.errors > 0 then "ÉCHEC" else "ok" end)") | join(", ") | "   " + .' "$tmp/deny.json"
echo "-- quelques doublons"; jq -r 'select(.type=="diagnostic") | .fields | select(.code=="duplicate") | "   \(.graphs[0].Krate.name) : \(.graphs | map(.Krate.version) | join(", "))"' "$tmp/deny.json" | grep -E "^   (syn|reqwest|tungstenite|rand|base64) :"
echo "-- cargo deny check, politique définitive (deny.toml)"; (cd "$exemples" && cargo deny --color never --format json check 2> "$tmp/deny.json") && echo "   (code de sortie : 0)"; jq -r 'select(.type=="diagnostic") | .fields | select(.severity=="error") | "   \(.code) : \(.graphs[0].Krate.name) \(.graphs[0].Krate.version), \(.message)"' "$tmp/deny.json" | sort; jq -r 'select(.type=="diagnostic") | .fields | select(.severity=="warning") | .code' "$tmp/deny.json" | sort | uniq -c | sed "s/^ */   avertissements /"; jq -r 'select(.type=="summary") | .fields | to_entries | map("\(.key) \(if .value.errors > 0 then "ÉCHEC" else "ok" end)") | join(", ") | "   " + .' "$tmp/deny.json"

echo
echo "== 3. compilation croisée et images"
T=$tmp/croise; M=$exemples/cicd; for c in x86_64-unknown-linux-gnu x86_64-unknown-linux-musl aarch64-unknown-linux-musl; do (cd "$exemples" && CARGO_TARGET_DIR=$T cargo build --locked -q --release -p cicd --target $c --config 'target.aarch64-unknown-linux-musl.linker="rust-lld"'); f=$T/$c/release/cicd; echo "-- --target $c : $(stat -c %s $f | numfmt --to=iec --suffix=o)"; file -b $f | sed -E "s/, BuildID[^,]*//; s/^/   /"; done; echo "-- exécution du binaire musl x86-64"; $T/x86_64-unknown-linux-musl/release/cicd --version | sed "s/^/   /"
echo "-- une crate avec du C (aws-lc-rs), pour aarch64-unknown-linux-musl"; (cd "$exemples/cicd/c-aarch64" && CARGO_TARGET_DIR="$tmp/c" cargo build --locked -q --release --target aarch64-unknown-linux-musl --config 'target.aarch64-unknown-linux-musl.linker="rust-lld"' 2>&1 || true) | grep -m1 -o "failed to find tool[^:]*" | sed "s/^/   /"
T=$tmp/croise; M=$exemples/cicd; moteur=$(command -v podman || command -v docker); cp $T/x86_64-unknown-linux-gnu/release/cicd "$tmp/cicd-gnu"; cp $T/x86_64-unknown-linux-musl/release/cicd "$tmp/cicd-musl"; for i in debian scratch; do "$moteur" build -q -f $M/Containerfile.$i -t localhost/cicd:$i "$tmp" >/dev/null; done; echo "-- images"; for i in debian scratch; do echo "   cicd:$i  $("$moteur" image inspect --format "{{.Size}}" localhost/cicd:$i | numfmt --to=iec --suffix=o)"; done; echo "-- $moteur run cicd:scratch, puis curl /sante"; "$moteur" rm -f v13-cicd >/dev/null 2>&1; "$moteur" run -d --rm --name v13-cicd -p 58080:8080 localhost/cicd:scratch >/dev/null; for i in $(seq 1 20); do curl -s http://127.0.0.1:58080/sante >/dev/null && break; sleep 0.25; done; echo "   $(curl -s http://127.0.0.1:58080/sante)"; echo "   utilisateur : $("$moteur" inspect --format "{{.Config.User}}" v13-cicd)"; ("$moteur" exec v13-cicd /bin/sh 2>&1 || true) | head -1 | sed -E "s/^Error: //; s/^/   sh dans le conteneur : /"; d=$(date +%s.%N); "$moteur" stop v13-cicd >/dev/null; echo "-- $moteur stop (SIGTERM) : $(echo "$(date +%s.%N) - $d" | bc | xargs printf "%.1f") s"
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/pipeline/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/dependances/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/images/resultats.txt"
