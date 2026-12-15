#!/usr/bin/env bash
# Chapitre I.3.2 : les mêmes programmes en Go et en Rust, mesurés.
#   ./demo.sh > resultats.txt
# Nécessite Go, Rust (cargo) et /usr/bin/time. Aucun conteneur, aucun réseau.
#
# 1. Compilation : bibliothèque standard déjà compilée des deux côtés (Rust la
#    livre compilée ; pour Go, un cache neuf est préchauffé par un programme
#    qui importe les mêmes paquets), seul le programme est compilé.
# 2. Exécution : chaque programme trois fois ; durée et mémoire maximale
#    (RSS) par /usr/bin/time, le reste par le programme lui-même.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH" LC_NUMERIC=C
cd "$(dirname "$0")/../../../../../exemples"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT

echo "== machine : $(LC_ALL=C lscpu | sed -n 's/^Model name: *//p'), $(nproc) fils"
echo "== $(go version)"
echo "== $(rustc --version)"

echo
echo "== compilation (programme seul, bibliothèque standard déjà compilée)"
export GOCACHE="$tmp/gocache"
mkdir -p "$tmp/chauffe"
cat > "$tmp/chauffe/main.go" <<'GO'
package main

import (
	"cmp"
	"fmt"
	"runtime"
	"slices"
	"time"
)

func main() { fmt.Println(cmp.Compare(1, 2), slices.Max([]int{1}), runtime.NumCPU(), time.Now()) }
GO
(cd "$tmp/chauffe" && go mod init chauffe >/dev/null 2>&1 && go build -o /dev/null .)
debut=$(date +%s.%N)
(cd go-et-rust/go && go build -o "$tmp/go/" ./cmd/...)
printf "Go   : %.1f s\n" "$(echo "$(date +%s.%N) - $debut" | bc)"
cargo build -q --release -p go-et-rust 2>/dev/null   # dépendances du profil
cargo clean -q --release -p go-et-rust
debut=$(date +%s.%N)
cargo build -q --release -p go-et-rust
printf "Rust : %.1f s\n" "$(echo "$(date +%s.%N) - $debut" | bc)"

echo
echo "== taille des binaires"
for p in agregation cache; do
	printf "%-11s Go %5d Kio   Rust %5d Kio\n" "$p" \
		$(( $(stat -c %s "$tmp/go/$p") / 1024 )) $(( $(stat -c %s "target/release/$p") / 1024 ))
done

for p in agregation cache; do
	for langage in Go Rust; do
		[ "$langage" = Go ] && bin="$tmp/go/$p" || bin="target/release/$p"
		echo
		echo "== $p, $langage"
		for essai in 1 2 3; do
			/usr/bin/time -f "durée %e s, mémoire max %M Kio" -o "$tmp/time" "$bin" > "$tmp/sortie"
			[ "$essai" = 1 ] && grep -v '^latence\|^ramasse' "$tmp/sortie"
			echo "essai $essai : $(cat "$tmp/time")"
			grep '^latence\|^ramasse' "$tmp/sortie" | sed 's/^/          /' || true
		done
	done
done
