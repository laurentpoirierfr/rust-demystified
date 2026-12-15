#!/usr/bin/env bash
# Chapitre I.1.3 : le même code selon l'édition, et deux éditions dans un
# même programme.
#   ./demo.sh > resultats.txt
# Nécessite rustc et cargo (rustup). Aucun conteneur.
set -uo pipefail
cd "$(dirname "$0")/../../../../../exemples/introduction"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT

echo "== $(rustc --version)"
for ed in 2021 2024; do
	echo
	echo "== rustc --edition $ed refus/gen.rs"
	rustc --edition "$ed" --color never -o "$tmp/gen" refus/gen.rs 2>&1
	code=$?
	if [ "$code" = 0 ]; then "$tmp/gen"; code=$?; fi
	echo "(code de sortie : $code)"
done

echo
echo "== cargo run --bin editions (paquet 2024, bibliothèque 2015)"
cargo run -q --bin editions 2>&1
echo "(code de sortie : $?)"
