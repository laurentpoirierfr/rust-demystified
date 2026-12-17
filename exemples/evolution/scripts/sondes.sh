#!/usr/bin/env bash
# Demande à nightly depuis quelle version chaque fonctionnalité de
# temoins/sondes.rs est stable (lint stable_features), à partir de 1.$1.
set -euo pipefail
cd "$(dirname "$0")/.."
echo "-- $(rustc +nightly --version) : #![feature(…)] sur des fonctionnalités du langage"
sortie=$(mktemp -d); trap 'rm -rf "$sortie"' EXIT
(rustc +nightly --color never --edition 2024 temoins/sondes.rs -o "$sortie/sondes" 2>&1 || true) \
    | grep -oE 'the feature `[a-z0-9_]+` has been stable since [0-9.]+' \
    | sed -E 's/the feature `([^`]+)` has been stable since 1\.([0-9]+)\.0/\2 \1/' \
    | sort -k1,1n -k2,2 | awk -v min="$1" '$1>=min {printf "   1.%s  %s\n", $1, $2}'
