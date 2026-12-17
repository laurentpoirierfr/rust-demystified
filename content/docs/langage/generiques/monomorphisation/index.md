---
title: "II.9.3 La monomorphisation"
weight: 3
---

# II.9.3 La monomorphisation

## Une copie par type

Pour exécuter `plus_grand(3490, 2450)` et `plus_grand("Moulin", "Filtre")`,
le compilateur produit deux fonctions : `plus_grand::<i32>` et
`plus_grand::<&str>`, chacune compilée et optimisée pour son type, comme si
on les avait écrites à la main. Il n'y a ni boîte, ni vtable, ni
vérification de type à l'exécution : c'est ce qui rendait la version
générique la plus rapide au [chapitre II.8](../../traits/dynamique/).

Le prix est ailleurs : chaque copie prend de la place dans le binaire, et du
temps à compiler. Pour le mesurer, deux programmes déclarent les mêmes 60
types de lignes (générés par une macro, chapitre II.16), et appellent la même
fonction de résumé : tri des lignes, regroupement par tranche de prix
([`src/bin/mono_generique.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/generiques/src/bin/mono_generique.rs)) :

```rust
fn resume<T: Montant>(lignes: &mut [T]) -> (u64, u64, u64) {
    lignes.sort_by_key(|l| l.centimes());
    let mut tranches: HashMap<u64, Vec<&T>> = HashMap::new();
    for l in lignes.iter() {
        tranches.entry(l.centimes() / 1000).or_default().push(l);
    }
    let total = lignes.iter().map(|l| l.centimes()).sum();
    let mediane = lignes[lignes.len() / 2].centimes();
    (total, mediane, tranches.len() as u64)
}
```

L'autre programme,
[`src/bin/mono_dyn.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/generiques/src/bin/mono_dyn.rs),
écrit le même corps pour `&mut [&dyn Montant]`. Le script
[`demo.sh`](../fonctions/demo.sh) compile chacun trois fois depuis zéro, puis
compte les copies de `resume` dans le binaire avec `nm`. Sortie :
[`resultats.txt`](resultats.txt).

```text
== 3. monomorphisation : 60 types, générique ou dyn
   mono_generique : compilé en 2.30s
   mono_dyn : compilé en 0.29s
   mono_generique : compilé en 2.32s
   mono_dyn : compilé en 0.28s
   mono_generique : compilé en 2.29s
   mono_dyn : compilé en 0.28s
   mono_generique   603104 octets, 60 copies de resume
   mono_dyn         479432 octets,  1 copies de resume
-- cargo run --release --bin mono_generique
total 73560
-- cargo run --release --bin mono_dyn
total 73560
```

- **60 copies** de `resume` dans la version générique, une seule avec
  `dyn`. Chaque copie embarque aussi sa propre version du tri et de la table
  de hachage, elles-mêmes génériques.
- Le binaire grandit de **124 Kio**, environ 2 Kio par type.
- La compilation passe de **0,3 s à 2,3 s** : huit fois plus, pour optimiser
  60 fonctions au lieu d'une.

Le coût dépend de la taille du code générique. Une première version de ce
programme ne triait qu'un `Vec<u64>` intermédiaire, le même pour tous les
types : la partie copiée était minuscule, et les deux binaires avaient la
même taille à 250 octets près. C'est le code qui manipule **`T` lui-même**
(le tri des lignes, la table de `&T`) qui se multiplie.

## Quand s'en soucier

Dans la plupart des programmes, les génériques sont utilisés avec quelques
types, et le coût est négligeable devant le gain à l'exécution. Il devient
visible dans deux situations :

- une bibliothèque très générique utilisée avec beaucoup de types : les
  temps de compilation de certains projets Rust viennent de là ;
- l'embarqué, où chaque kilo-octet du binaire compte.

Deux remèdes :

- passer à `dyn` aux endroits où la vitesse importe peu, comme ici, où le
  résumé de deux lignes n'est pas une boucle chaude ;
- garder une enveloppe générique minuscule qui convertit aussitôt vers une
  fonction non générique. La bibliothèque standard le fait souvent :
  `fs::read<P: AsRef<Path>>(chemin: P)` appelle une fonction interne qui
  prend un simple `&Path`.

## Ce qu'il faut retenir du chapitre

- **Un générique s'écrit une fois pour une famille de types**, et les
  contraintes disent ce qu'il attend de `T`.
- **Le corps est vérifié une fois, avec les contraintes seules** (E0369),
  et chaque appel avec un type qui ne convient pas est refusé (E0277).
- **`where` et les blocs `impl` contraints** ajoutent des méthodes aux seuls
  types qui le permettent.
- **Un type fantôme** distingue `Id<Produit>` d'`Id<Client>` pour 0 octet
  de plus (E0308).
- **La monomorphisation copie le code pour chaque type** : la vitesse d'un
  code écrit à la main, au prix ici de 124 Kio et de huit fois plus de temps
  de compilation pour 60 types. `dyn` en est l'inverse.
