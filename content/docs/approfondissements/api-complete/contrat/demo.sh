#!/usr/bin/env bash
# Chapitre V.3 : une API web complète.
#   ./demo.sh
# Résume le contrat OpenAPI tiré du code de exemples/api-boutique, envoie des
# requêtes au routeur sans réseau (tower oneshot) et affiche les réponses, puis
# lance les tests, dont celui qui compare le contrat du code au contrat publié,
# une fois tel quel et une fois avec un contrat publié qui a renommé un champ.
# Nécessite cargo et python3.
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
    (cd "$exemples/api-boutique" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p api-boutique --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p api-boutique)

echo
echo "== 1. le contrat tiré du code"
lance contrat
echo '-- openapi.json : le schéma NouveauProduit'; python3 -c 'import json,sys; print(json.dumps(json.load(open(sys.argv[1]))["components"]["schemas"]["NouveauProduit"], indent=2, ensure_ascii=False))' "$exemples/api-boutique/openapi.json" | sed 's/^/   /'

echo
echo "== 2. des réponses d'erreur"
lance requetes succes
lance requetes validation

echo
echo "== 3. les tests"
echo '-- cargo test -- --test-threads=1'; (cd "$exemples" && cargo test --locked -p api-boutique -- --test-threads=1 2>&1) | grep -E '^test [a-z0-9_:]+ \.\.\. ' | sed 's/^/   /'
python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); s=d["components"]["schemas"]
for n in ("Produit","NouveauProduit"):
    p=s[n]["properties"]; p["prix"]=p.pop("prix_centimes"); s[n]["required"]=["prix" if r=="prix_centimes" else r for r in s[n]["required"]]
json.dump(d,open(sys.argv[2],"w"),indent=2)' "$exemples/api-boutique/openapi.json" "$tmp/publie.json"
echo '-- CONTRAT=publie.json cargo test le_contrat   (le contrat publié dit « prix »)'; (cd "$exemples" && CONTRAT="$tmp/publie.json" cargo test --locked -q -p api-boutique --test api le_contrat 2>&1 || true) | sed -n '/panicked/,/si le changement/p'
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g; s#finished in [0-9.]+s#finished in …s#g" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/contrat/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/erreurs/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/tests/resultats.txt"
