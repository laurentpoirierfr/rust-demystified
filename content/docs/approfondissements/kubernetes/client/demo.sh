#!/usr/bin/env bash
# Chapitre V.14 : Kubernetes avec kube-rs.
#   ./demo.sh
# Crée un cluster minikube jetable (profil rd-v14, pilote podman, kubeconfig
# dans un dossier temporaire : la configuration kubectl de l'utilisateur n'est pas
# touchée), y charge l'image du service cicd (chapitre V.13), puis lance les
# programmes de exemples/kubernetes : client, définition de ressource, opérateur.
# Le profil est supprimé à la fin. Nécessite cargo, minikube, Podman et la cible
# x86_64-unknown-linux-musl.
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
    (cd "$exemples/kubernetes" && rustc --edition 2024 --color never --out-dir "$tmp" "refus/$1.rs" 2>&1) \
        || echo "(code de sortie : $?)"
}
lance() {
    local bin=$1; shift
    echo "-- cargo run --bin $bin${1:+ -- $*}"
    (cd "$exemples" && cargo run --locked -q -p kubernetes --bin "$bin" -- "$@" 2>&1) || echo "(code de sortie : $?)"
}

{
echo "== $(rustc --version)"
(cd "$exemples" && cargo build --locked -q -p kubernetes)

echo
echo "== 1. le client"
export KUBECONFIG="$tmp/kubeconfig"; moteur=$(command -v podman || command -v docker); minikube delete -p rd-v14 >/dev/null 2>&1 || true; minikube start -p rd-v14 --driver=podman --container-runtime=containerd --kubernetes-version=v1.37.0 --nodes=1 --cpus=2 --memory=3g >/dev/null 2>&1; echo "-- minikube start -p rd-v14 : $(kubectl get nodes --no-headers | wc -l) nœud"; (cd "$exemples" && cargo build --locked -q --release -p cicd --target x86_64-unknown-linux-musl); cp "$CARGO_TARGET_DIR/x86_64-unknown-linux-musl/release/cicd" "$tmp/cicd-musl"; "$moteur" build -q -f "$exemples/cicd/Containerfile.scratch" -t localhost/cicd:scratch "$tmp" >/dev/null; "$moteur" save -q -o "$tmp/cicd.tar" localhost/cicd:scratch; minikube -p rd-v14 image load "$tmp/cicd.tar" >/dev/null 2>&1; echo "-- image chargée dans le cluster : $(minikube -p rd-v14 image ls | grep cicd)"
lance client

echo
echo "== 2. une ressource Vitrine"
lance crd

echo
echo "== 3. l'opérateur"
lance operateur
minikube delete -p rd-v14 >/dev/null 2>&1; echo "-- minikube delete -p rd-v14"
} > "$sortie"

# Ce qui change d'une exécution ou d'une machine à l'autre.
sed -i -E "s#$tmp#~/tmp#g; s#$HOME#~#g; s#thread '([^']*)' \([0-9]+\)#thread '\1' (…)#g; s/resourceVersion [0-9]+/resourceVersion …/; s/lu en [0-9]+/lu en …/; s/nouvelle version [0-9]+/nouvelle version …/" "$sortie"

entete=$(sed -n '1p' "$sortie")
etape() { awk -v d="$1" -v f="$2" '$0 ~ "^== " d "\\." {p=1} $0 ~ "^== " f "\\." {p=0} p' "$sortie"; }
{ echo "$entete"; echo; etape 1 2; } > "$page/client/resultats.txt"
{ echo "$entete"; echo; etape 2 3; } > "$page/crd/resultats.txt"
{ echo "$entete"; echo; etape 3 99; } > "$page/operateur/resultats.txt"
