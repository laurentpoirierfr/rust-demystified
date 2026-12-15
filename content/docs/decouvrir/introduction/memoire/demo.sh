#!/usr/bin/env bash
# Chapitre I.1.1 : le même bug de panier en C++ et en Go.
#   ./demo.sh > resultats.txt
# Nécessite g++ (avec AddressSanitizer) et Go. Aucun conteneur.
set -uo pipefail
cd "$(dirname "$0")/../../../../../exemples/introduction/autres"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT

echo "== $(g++ --version | head -1)"
echo "== C++, compilé sans contrôle (g++ -O0)"
g++ -std=c++20 -O0 -o "$tmp/panier" panier.cpp
"$tmp/panier"; echo "(code de sortie : $?)"

echo
echo "== C++, compilé avec AddressSanitizer (g++ -fsanitize=address)"
echo "   (lignes principales du rapport ; numéro de processus, adresses et"
echo "   chemin masqués, car ils changent d'une exécution à l'autre)"
g++ -std=c++20 -O0 -g -fsanitize=address -o "$tmp/panier-asan" panier.cpp
ASAN_OPTIONS=color=never "$tmp/panier-asan" 2>&1 |
	grep -E 'ERROR: AddressSanitizer|^WRITE|SUMMARY|freed by|previously allocated' |
	sed -E 's/^==[0-9]+==/==…==/; s/0x[0-9a-f]+/0x…/g; s#/[^ ]*/autres/##; s/ +$//'
echo "(code de sortie : ${PIPESTATUS[0]})"

echo
echo "== $(go version)"
echo "== Go (go run panier.go)"
go run panier.go; echo "(code de sortie : $?)"
