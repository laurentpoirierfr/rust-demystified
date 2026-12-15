#!/usr/bin/env bash
# Chapitre I.2.3 : créer un environnement virtuel Python avec l'outil standard
# (python3 -m venv, écrit en Python) et avec uv (écrit en Rust).
#   ./demo.sh > resultats.txt
# Nécessite python3 et uv. Aucun accès au réseau : les deux environnements
# sont créés nus, sans installer pip, dans un dossier temporaire supprimé à la
# fin. Chaque commande est lancée une fois pour chauffer le cache, puis dix
# fois ; on garde la médiane.
set -euo pipefail
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT

echo "== machine : $(LC_ALL=C lscpu | sed -n 's/^Model name: *//p'), $(nproc) fils"
echo "== $(python3 --version)"
echo "== $(uv --version)"
echo "== dossier temporaire : $(df --output=fstype "$tmp" | tail -1)"
echo

export TMPV="$tmp"
python3 - <<'PY'
import os, shutil, statistics, subprocess, time

commandes = [
    ("python3 -c pass (démarrage)", ["python3", "-c", "pass"]),
    ("python3 -m venv --without-pip", ["python3", "-m", "venv", "--without-pip"]),
    ("uv venv", ["uv", "venv", "--quiet", "--no-config"]),
]

def mesure(cmd):
    durees = []
    for i in range(11):
        cible = os.path.join(os.environ["TMPV"], "env")
        shutil.rmtree(cible, ignore_errors=True)
        t = time.perf_counter()
        subprocess.run(cmd + [cible], check=True)
        if i > 0:                      # le premier passage chauffe le cache
            durees.append(time.perf_counter() - t)
    return durees

print(f"{'commande':<32}{'médiane':>10}{'min':>10}{'max':>10}")
for nom, cmd in commandes:
    d = [x * 1000 for x in mesure(cmd)]
    print(f"{nom:<32}{statistics.median(d):>8.1f}ms"
          f"{min(d):>8.1f}ms{max(d):>8.1f}ms")
PY
