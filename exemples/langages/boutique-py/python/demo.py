"""Le module boutique_rs, écrit en Rust, utilisé depuis Python."""

import re
import time

import boutique_rs

print("-- le module, vu de Python")
print(f"   boutique_rs.remise.__text_signature__ = {boutique_rs.remise.__text_signature__}")
print(f"   boutique_rs.remise.__doc__ = {boutique_rs.remise.__doc__!r}")
print(f"   remise(3490, 10) = {boutique_rs.remise(3490, 10)}")

panier = boutique_rs.Panier()
panier.ajouter("CAF-0042", 3490, 10)
print(f"   panier.total = {panier.total}")
try:
    panier.ajouter("caf-42", 100, 1)
except ValueError as e:
    print(f"   ValueError : {e}")

# Un million de références, une sur trois invalide.
references = [f"CAF-{i % 10000:04d}" if i % 3 else f"caf-{i}" for i in range(1_000_000)]
MOTIF = re.compile(r"[A-Z]{3}-[0-9]{4}")


def valide_python(r):
    return MOTIF.fullmatch(r) is not None


def mesurer(nom, f):
    debut = time.perf_counter()
    n = f()
    duree = time.perf_counter() - debut
    print(f"   {nom:<44} {n} valides, {duree * 1000:5.0f} ms, {duree * 1e9 / len(references):4.0f} ns par référence")


print("-- un million de références")
mesurer("Python, expression régulière", lambda: sum(1 for r in references if valide_python(r)))
mesurer("Rust, un appel par référence", lambda: sum(1 for r in references if boutique_rs.reference_valide(r)))
mesurer("Rust, un appel, liste copiée en Vec<String>", lambda: boutique_rs.compter_valides(references))
mesurer("Rust, un appel, chaînes lues sans copie", lambda: boutique_rs.compter_valides_sans_copie(references))
