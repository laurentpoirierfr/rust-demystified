#!/usr/bin/env bash
# Chapitre I.4 : installer Rust avec rustup dans un conteneur Debian jetable,
# fixer la version d'un projet, et produire un binaire statique (musl).
#   ./demo.sh
# La sortie est découpée en trois fichiers, un par page du chapitre :
# rustup/resultats.txt (étape 1), version/resultats.txt (étapes 2 et 3),
# cibles/resultats.txt (étape 4).
# Nécessite docker ou podman, et l'accès au réseau (Debian, static.rust-lang.org).
# Rien n'est installé sur la machine : le conteneur est supprimé à la fin.
# Versions figées : rustup 1.29.3, Rust 1.100.1 et 1.85.0.
set -euo pipefail
page=$(cd "$(dirname "$0")/.." && pwd)
cd "$(dirname "$0")/../../../../../exemples/installation"
tmp=$(mktemp); trap 'rm -f "$tmp"' EXIT
IMAGE=docker.io/library/debian:trixie

docker pull -q "$IMAGE" >/dev/null 2>&1
docker run --rm -i -v "$PWD/boutique:/exemples/boutique:ro" "$IMAGE" bash -s <<'CONTENEUR' 2>&1 | grep -v '^Emulate Docker CLI' > "$tmp"
set -euo pipefail
export LC_ALL=C.UTF-8
# Préalables : certificats, curl, et un éditeur de liens (gcc, libc6-dev).
apt-get -qq update >/dev/null
apt-get -qq install -y --no-install-recommends ca-certificates curl gcc libc6-dev file >/dev/null 2>&1
echo "== Debian $(cat /etc/debian_version), $(uname -m)"

echo
echo "== 1. installation : rustup-init --profile minimal --default-toolchain 1.100.1"
curl -sSf -o /tmp/rustup-init \
	https://static.rust-lang.org/rustup/archive/1.29.3/x86_64-unknown-linux-gnu/rustup-init
chmod +x /tmp/rustup-init
debut=$(date +%s)
/tmp/rustup-init -y -q --profile minimal --default-toolchain 1.100.1 --no-modify-path >/dev/null 2>&1
fin=$(date +%s)
. "$HOME/.cargo/env"
echo "durée (réseau compris) : $((fin - debut)) s"
rustup --version 2>/dev/null
rustc --version
cargo --version
echo "composants installés :"
rustup component list --installed | sed 's/^/  /'
echo "place occupée : ~/.rustup $(du -sh ~/.rustup | cut -f1), ~/.cargo $(du -sh ~/.cargo | cut -f1)"

echo
echo "== 2. un projet qui fixe sa chaîne d'outils (rust-toolchain.toml : 1.85.0)"
cp -r /exemples/boutique /tmp/boutique && cd /tmp/boutique
echo "-- cargo run (la chaîne 1.85.0 n'est pas encore installée)"
cargo run -q 2>&1
echo "-- rustc --version, dans le projet puis ailleurs"
rustc --version
cd / && rustc --version
cd /tmp/boutique && rustup show active-toolchain

echo
echo "== 3. rust-version = \"1.100\" avec la chaîne 1.85.0"
cp -r /tmp/boutique /tmp/exigeante && cd /tmp/exigeante
sed -i 's/^rust-version = .*/rust-version = "1.100"/' Cargo.toml
cargo build -q 2>&1 || echo "(code de sortie : $?)"

echo
echo "== 4. un binaire statique : la cible x86_64-unknown-linux-musl"
cp -r /tmp/boutique /tmp/statique && cd /tmp/statique && rm rust-toolchain.toml
rustup target add x86_64-unknown-linux-musl >/dev/null 2>&1
cargo build -q --release
cargo build -q --release --target x86_64-unknown-linux-musl
for b in target/release/boutique target/x86_64-unknown-linux-musl/release/boutique; do
	echo "$b"
	echo "  $(file -b "$b" | sed 's/, BuildID[^,]*//; s/, with debug_info//')"
	echo "  taille : $(( $(stat -c %s "$b") / 1024 )) Kio"
	echo "  ldd : $(ldd "$b" 2>&1 | awk '/statically/ {sub(/^[ \t]+/, ""); print; next} {printf "%s ", $1}' | sed 's/ $//')"
	echo "  exécution : $("$b")"
done
CONTENEUR

# Découpage : l'en-tête (version de Debian) va dans chaque fichier.
entete=$(sed -n '1p' "$tmp")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$tmp"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/rustup/resultats.txt"
{ echo "$entete"; echo; etape 2 4; } > "$page/version/resultats.txt"
{ echo "$entete"; echo; etape 4 9; } > "$page/cibles/resultats.txt"
wc -l "$page"/*/resultats.txt
