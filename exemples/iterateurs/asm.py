#!/usr/bin/env python3
"""Compare le code assembleur de ca_boucle et ca_iterateurs.

    asm.py fichier.s

Normalise les étiquettes (.LBB2_5 → L5), retire les directives, compte les
instructions, liste celles qui ne figurent que d'un côté, puis affiche les
deux fonctions côte à côte.
"""
import re
import sys
from collections import Counter

lignes = open(sys.argv[1]).read().split("\n")


def corps(nom):
    debut = lignes.index(nom + ":")
    sortie = []
    for ligne in lignes[debut + 1:]:
        if ".cfi_endproc" in ligne:
            break
        ligne = ligne.strip().replace("\t", " ")
        if not ligne or ligne.startswith((".cfi", "#", ".p2align", ".Lfunc_end", ".size")):
            continue
        sortie.append(re.sub(r"\.LBB\d+_(\d+)", r"L\1", ligne))
    return sortie


def instructions(corps):
    return [re.sub(r"L\d+", "L", l) for l in corps if not l.endswith(":")]


a, b = corps("ca_boucle"), corps("ca_iterateurs")
ia, ib = instructions(a), instructions(b)
print(f"-- ca_boucle : {len(ia)} instructions · ca_iterateurs : {len(ib)} instructions")
seul_a = list((Counter(ia) - Counter(ib)).elements())
seul_b = list((Counter(ib) - Counter(ia)).elements())
print(f"-- instructions présentes d'un seul côté : {len(seul_a)} et {len(seul_b)}")
for x, y in zip(seul_a + [""] * len(seul_b), seul_b + [""] * len(seul_a)):
    if x or y:
        print(f"   {x:<34} | {y}")
print("-- côte à côte")
for x, y in zip(a + [""] * (len(b) - len(a)), b + [""] * (len(a) - len(b))):
    print(f"   {x:<34} | {y}")
