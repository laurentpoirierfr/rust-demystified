---
title: "V.18.1 Python avec PyO3"
weight: 1
---

# V.18.1 Python avec PyO3

## Un module Python écrit en Rust

**PyO3** relie Rust et l'interpréteur Python : des fonctions et des classes
Rust deviennent des fonctions et des classes Python. **maturin** compile la
crate en module natif et en fait un paquet installable (une *wheel*).
polars, pydantic-core, orjson ou tokenizers sont faits ainsi
([`boutique-py/src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/langages/boutique-py/src/lib.rs)) :

```rust
/// La remise, en centimes, pour une quantité d'un produit.
#[pyfunction]
fn remise(prix_centimes: u64, quantite: u32) -> u64 {
    boutique_tarif::remise(prix_centimes, quantite)
}
```

```rust
    /// Ajoute une ligne ; une référence invalide lève ValueError.
    fn ajouter(&mut self, reference: &str, prix_centimes: u64, quantite: u32) -> PyResult<()> {
        self.0
            .ajouter(reference, prix_centimes, quantite)
            .map_err(|e| PyValueError::new_err(e.to_string()))
    }
```

La fonction ne fait que déléguer à `boutique-tarif` : le module Python
est une fine couche de traduction, et les règles restent testées par
`cargo test`. Avec la fonctionnalité `abi3-py310`, un seul module sert
toutes les versions de Python à partir de 3.10. Sortie du script
[`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- maturin develop --release : construit le module et l’installe dans un environnement virtuel
   boutique_rs.abi3.so : 675824 octets, pour Python 3.14.4
-- le module, vu de Python
   boutique_rs.remise.__text_signature__ = (prix_centimes, quantite)
   boutique_rs.remise.__doc__ = "La remise, en centimes, pour une quantité d'un produit."
   remise(3490, 10) = 3490
   panier.total = 31410
   ValueError : référence invalide : "caf-42"
```

Vu de Python, rien ne trahit Rust : la signature et la documentation
viennent des noms et des commentaires `///`, l'`Err` devient une
exception `ValueError` qu'on attrape avec `try`. Un `u32` refuse un
nombre négatif ou trop grand (`OverflowError`), sans code de validation.

## Le coût de la frontière

Un million de références à valider, une sur trois invalide, de trois
façons ([`boutique-py/python/demo.py`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/langages/boutique-py/python/demo.py)) :

```text
-- un million de références
   Python, expression régulière                 666666 valides,   203 ms,  203 ns par référence
   Rust, un appel par référence                 666666 valides,    68 ms,   68 ns par référence
   Rust, un appel, liste copiée en Vec<String>  666666 valides,    66 ms,   66 ns par référence
   Rust, un appel, chaînes lues sans copie      666666 valides,    14 ms,   14 ns par référence
```

Un appel par référence est trois fois plus rapide que Python, mais la
validation elle-même prend quelques nanosecondes : le reste est la boucle
Python et la traversée de la frontière. Passer toute la liste en un appel
ne gagne presque rien si PyO3 la **convertit** en `Vec<String>` : un
million d'allocations et de copies. Lire les chaînes Python en place, sans
les copier, donne 14 ns par référence, quinze fois mieux que Python :

```rust
fn compter_valides_sans_copie(references: &Bound<'_, PyList>) -> PyResult<usize> {
    let mut n = 0;
    for r in references.iter() {
        if boutique_tarif::reference_valide(r.cast::<PyString>()?.to_str()?) {
            n += 1;
        }
    }
    Ok(n)
}
```

La leçon vaut pour tous les langages : **ce qui coûte, c'est de traverser
et de convertir**, pas de calculer. Une bonne interface Rust pour Python
prend des lots (une liste, un tableau numpy, une colonne Arrow), et les lit
sans les copier.

## Le verrou global

L'interpréteur Python n'exécute du Python que dans un fil à la fois (le
**GIL**). Une fonction Rust qui calcule longtemps peut le relâcher, pour
que les autres fils Python avancent pendant ce temps : c'est
`py.detach(|| ...)`, que fait la fonction `compter_valides`. Le code
dans la fermeture ne doit plus toucher aux objets Python ; le compilateur
le vérifie, car ils ne sont pas `Send`.
