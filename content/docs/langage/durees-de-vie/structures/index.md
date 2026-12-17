---
title: "II.5.3 Les structures qui empruntent, et 'static"
weight: 3
---

# II.5.3 Les structures qui empruntent, et `'static`

## Une structure qui contient une référence

Une étiquette de prix n'a pas besoin de sa propre copie du nom du produit :
elle peut l'emprunter
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/durees-de-vie/src/lib.rs)) :

```rust
pub struct Etiquette<'a> {
    pub produit: &'a str,
    pub centimes: u32,
}
```

Le `<'a>` fait partie du type : une `Etiquette<'a>` ne peut pas survivre au
texte qu'elle emprunte. Le compilateur applique à toute la structure la
vérification de la [page II.5.1](../survie/), comme à une simple référence.

## L'import sans copie, mesuré

Le gain se mesure sur un gros volume. La boutique importe un catalogue d'un
million de lignes `référence;produit;prix`. Deux façons de découper chaque
ligne :

```rust
pub struct LigneEmpruntee<'a> {
    pub reference: &'a str, // emprunté au texte importé
    pub produit: &'a str,
    pub centimes: u32,
}

pub struct LignePossedee {
    pub reference: String, // copié dans une nouvelle allocation
    pub produit: String,
    pub centimes: u32,
}
```

Le programme
[`src/bin/import.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/durees-de-vie/src/bin/import.rs)
installe un **allocateur compteur**, qui compte chaque allocation et chaque
octet demandé, puis importe le catalogue des deux façons. Le script
[`demo.sh`](../survie/demo.sh) le lance trois fois. Sortie :
[`resultats.txt`](resultats.txt).

```text
== 3. les structures qui empruntent, et 'static
-- cargo run --release --bin import
-- texte importé : 36 Mio, 1000000 lignes
   REF-0000003;Moulin manuel n°3;211
   emprunté  1000000 lignes ·        19 allocations ·    79 Mio alloués ·  66.4 ms
   copié     1000000 lignes ·   2000019 allocations ·   142 Mio alloués · 112.8 ms
…
   emprunté  1000000 lignes ·        19 allocations ·    79 Mio alloués ·  63.6 ms
   copié     1000000 lignes ·   2000019 allocations ·   142 Mio alloués · 115.5 ms
…
   emprunté  1000000 lignes ·        19 allocations ·    79 Mio alloués ·  62.4 ms
   copié     1000000 lignes ·   2000019 allocations ·   142 Mio alloués · 123.6 ms
```

| | Emprunté | Copié |
|---|---|---|
| allocations | 19 | 2 000 019 |
| octets alloués au total | 79 Mio | 142 Mio |
| temps, médiane de 3 exécutions | 63,6 ms | 115,5 ms |

- Les **19 allocations** de la version empruntée sont celles du vecteur
  résultat, qui double de taille en grandissant. Les champs ne coûtent
  rien : ce sont des adresses dans le texte déjà en mémoire.
- La version copiée ajoute **deux allocations par ligne**, une par
  `String`. C'est ce qui double presque le temps.
- Les octets sont comptés au total, réallocations comprises, et non au
  maximum atteint à un instant donné.

Le prix de l'emprunt : les lignes empruntées ne peuvent pas survivre au texte.
Si le texte importé doit être libéré, ou si les lignes doivent partir dans un
autre fil d'exécution qui vivra plus longtemps, il faut les copier. Le
compilateur ne laisse pas le choix se faire par erreur.

## `'static` : pour toute la durée du programme

`'static` est la durée de vie qui ne finit jamais. Une chaîne littérale,
`"Moulin"`, est rangée dans le binaire lui-même : elle existe du début à la
fin du programme, et son type est `&'static str`. Une étiquette qui emprunte
au catalogue constant peut donc vivre partout
([`src/bin/etiquettes.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/durees-de-vie/src/bin/etiquettes.rs)) :

```rust
const PRODUITS: [&str; 3] = ["Moulin", "Filtre", "Tasse"];

let vitrine: Etiquette<'static> = Etiquette {
    produit: PRODUITS[0],
    centimes: 3490,
};
```

`thread::spawn` exige `'static` de ce qu'il emporte : le fil d'exécution
lancé peut survivre à la fonction qui l'a créé, et ne peut donc rien lui
emprunter
([`refus/fil_static.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/durees-de-vie/refus/fil_static.rs)) :

```text
-- rustc --edition 2024 refus/fil_static.rs
error[E0373]: closure may outlive the current function, but it borrows `commande`, which is owned by the current function
 --> refus/fil_static.rs:7:29
  |
7 |     let fil = thread::spawn(|| {
  |                             ^^ may outlive borrowed value `commande`
8 |         println!("préparation de {} lignes", commande.len());
  |                                              -------- `commande` is borrowed here
…
help: to force the closure to take ownership of `commande` (and any other referenced variables), use the `move` keyword
```

Deux corrections : `move ||` donne la commande au fil d'exécution, qui la
possède désormais ; ou `thread::scope`, utilisé au
[chapitre II.4](../../emprunts/concurrence/), garantit que les fils se
terminent avant la fin du bloc, et autorise alors l'emprunt.

> [!WARNING]
> `T: 'static` ne veut pas dire « vit pour toujours ». Cela veut dire « ne
> contient aucune référence à durée limitée ». Un `String` ou un
> `Vec<Ligne>` est `'static` : il possède ses données, et peut être gardé
> aussi longtemps qu'on veut. Ajouter `'static` partout pour faire taire le
> compilateur, en revanche, revient souvent à demander l'impossible :
> emprunter à une valeur temporaire pour toujours.

## Ce qu'il faut retenir du chapitre

- **Une référence ne survit jamais à ce qu'elle emprunte.** Le compilateur
  compare la durée de l'emprunt à celle de la valeur : E0597, E0515.
- **Les durées de vie sont vérifiées fonction par fonction.** À la frontière,
  seule la signature compte ; c'est pourquoi elle doit parfois dire à quoi
  emprunte le résultat.
- **Une annotation `'a` décrit, elle ne change rien.** Elle ne prolonge
  aucune valeur et ne produit aucun code.
- **L'élision couvre les cas simples** : une seule référence en entrée, ou
  `&self`. Ailleurs, le compilateur demande (E0106).
- **Emprunter au lieu de copier évite des allocations** : 19 au lieu de
  2 millions pour un million de lignes, et un import presque deux fois plus
  rapide. En échange, les données empruntées restent attachées à leur source.
- **`'static` veut dire « sans référence limitée »**, pas « éternel » :
  une valeur qui possède ses données l'est.
