#!/usr/bin/env bash
# Compte, par version, les attributs #[stable(feature = "…", since = "1.NN.0")]
# des sources de la bibliothèque standard du compilateur stable (rust-src).
#   stabilisations.sh 86 100
set -euo pipefail
src="$(rustc +stable --print sysroot)/lib/rustlib/src/rust/library"
echo "-- $(rustc +stable --version) : attributs #[stable(since = …)] dans library/"
echo "   version  fonctionnalités  éléments  les plus fournies"
for v in $(seq "$1" "$2"); do
    grep -rhoE "stable\(feature = \"[^\"]+\", since = \"1\.$v\.0\"" "$src" --include=*.rs \
        | sed -E 's/.*feature = "([^"]+)".*/\1/' | sort | uniq -c | sort -k1,1rn -k2,2 \
        | awk -v v="1.$v" '{n++; t+=$1; if (n<=3) l=l (l=="" ? "" : " ") $2} END {printf "   %-8s %15d %9d  %s\n", v, n, t, l}'
done
