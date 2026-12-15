#!/usr/bin/env bash
# Chapitre I.1.2 : ce que le compilateur Rust refuse, et les versions corrigées.
#   ./demo.sh > resultats.txt
# Nécessite rustc et cargo (rustup). Aucun conteneur.
set -uo pipefail
cd "$(dirname "$0")/../../../../../exemples/introduction"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT

echo "== $(rustc --version)"
for f in panier stock; do
	echo
	echo "== rustc --edition 2024 refus/$f.rs"
	rustc --edition 2024 --color never --out-dir "$tmp" "refus/$f.rs" 2>&1
	echo "(code de sortie : $?)"
done

for b in panier stock; do
	echo
	echo "== cargo run --bin $b (version corrigée)"
	cargo run -q --bin "$b" 2>&1
	echo "(code de sortie : $?)"
done
