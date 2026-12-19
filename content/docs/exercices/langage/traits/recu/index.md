---
title: "VI.8.2 Le reçu, en texte ou en CSV"
weight: 2
---

# VI.8.2 Le reçu, en texte ou en CSV

*Reprend le chapitre [II.8 Les traits](../../../../langage/traits/) · `dyn Trait`, E0038, `&mut dyn Write`*

## L'énoncé

Le format du reçu est choisi par le client à l'exécution, d'où `Box<dyn Recu>`. Mais la méthode `ecrire` est générique sur la sortie :

```text
-- rustc --edition 2024 refus/vi08_recu.rs
error[E0038]: the trait `Recu` is not dyn compatible
  --> refus/vi08_recu.rs:17:25
   |
17 |     let format: Box<dyn Recu> = Box::new(Texte);
   |                         ^^^^ `Recu` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
  --> refus/vi08_recu.rs:5:8
   |
 4 | trait Recu {
   |       ---- this trait is not dyn compatible...
 5 |     fn ecrire<W: Write>(&self, total_centimes: u64, sortie: W) -> io::Result<()>;
   |        ^^^^^^ ...because method `ecrire` has generic type parameters
   = help: consider moving `ecrire` to another trait
   = help: only type `Texte` implements `Recu`; consider using it directly instead.
```

Réécrire le trait `Recu` pour qu'il soit utilisable en `dyn`, l'implémenter pour un reçu texte (« Total : 104,70 € ») et un reçu CSV, et écrire `format_recu(nom: &str) -> Option<Box<dyn Recu>>`.

## Les tests à faire passer

Ils sont dans [`src/vi08_traits/recu.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi08_traits/recu.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_format_choisi_a_l_execution() {
        let mut tampon = Vec::new();
        for nom in ["texte", "csv"] {
            format_recu(nom)
                .expect("format connu")
                .ecrire(10470, &mut tampon)
                .unwrap();
        }
        assert_eq!(
            String::from_utf8(tampon).unwrap(),
            "Total : 104,70 €\ntotal_centimes\n10470\n"
        );
        assert!(format_recu("pdf").is_none());
    }
}
```

{{% details title="Un indice" %}}
Une méthode générique a une version par type `W` : impossible de les mettre toutes dans la table de méthodes d'un `dyn Recu`. Une sortie `&mut dyn Write` est un seul type.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::io::{self, Write};

/// Un format de reçu, choisi à l'exécution.
pub trait Recu {
    fn ecrire(&self, total_centimes: u64, sortie: &mut dyn Write) -> io::Result<()>;
}

pub struct Texte;
pub struct Csv;

impl Recu for Texte {
    fn ecrire(&self, total_centimes: u64, sortie: &mut dyn Write) -> io::Result<()> {
        writeln!(
            sortie,
            "Total : {},{:02} €",
            total_centimes / 100,
            total_centimes % 100
        )
    }
}

impl Recu for Csv {
    fn ecrire(&self, total_centimes: u64, sortie: &mut dyn Write) -> io::Result<()> {
        writeln!(sortie, "total_centimes\n{total_centimes}")
    }
}

/// Le format demandé par le client, ou `None`.
pub fn format_recu(nom: &str) -> Option<Box<dyn Recu>> {
    match nom {
        "texte" => Some(Box::new(Texte)),
        "csv" => Some(Box::new(Csv)),
        _ => None,
    }
}
```

Avec `sortie: &mut dyn Write`, `ecrire` n'a plus qu'une version, que la table de méthodes (*vtable*) de `dyn Recu` peut contenir : le trait redevient compatible `dyn`. L'appelant passe toujours ce qu'il veut, un fichier, `stdout` ou un `Vec<u8>` comme dans le test. Le prix est un appel dynamique de plus pour chaque écriture, négligeable devant une écriture. L'autre solution, garder la méthode générique avec `where Self: Sized`, la retirerait des objets `dyn`, ce qui ne sert à rien ici.

Sortie du script [`demo.sh`](../paiement/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi08_traits::recu::
   test vi08_traits::recu::tests::le_format_choisi_a_l_execution ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
