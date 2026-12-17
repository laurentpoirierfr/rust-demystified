---
title: "III.1.3 Construire un texte"
weight: 3
---

# III.1.3 Construire un texte

## Un export CSV de 100 000 lignes

Le back-office exporte le catalogue en CSV. Le premier réflexe est de
concaténer des `format!`
([`src/bin/construire.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/texte/src/bin/construire.rs)) :

```rust
fn par_format() -> String {
    let mut texte = String::new();
    for i in 0..N {
        texte = texte + &format!("REF-{i:06};Produit {i};{},{:02}\n", i % 100, i % 7);
    }
    texte
}
```

`format!` crée une `String` par ligne, aussitôt copiée puis libérée.
`writeln!` écrit directement dans la `String` de destination, qui
implémente `std::fmt::Write`, sans chaîne intermédiaire. Avec
`with_capacity`, le tampon est réservé une fois :

```rust
fn par_write_capacite() -> String {
    let mut texte = String::with_capacity(N as usize * 32);
    for i in 0..N {
        writeln!(texte, "REF-{i:06};Produit {i};{},{:02}", i % 100, i % 7).unwrap();
    }
    texte
}
```

Un allocateur compteur, comme au [chapitre II.5](../../../langage/durees-de-vie/),
compte les allocations et les agrandissements. Meilleur de 5 passages, deux
exécutions. Sortie du script [`demo.sh`](../caracteres/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. construire un texte
-- cargo run --release --bin construire
-- un export CSV de 100000 lignes
   texte = texte + &format!(…)        3078890 octets · 100018 allocations ·  12.5 ms
   texte.push_str(&format!(…))        3078890 octets · 100018 allocations ·  11.8 ms
   writeln!(texte, …)                 3078890 octets ·     20 allocations ·   9.0 ms
   writeln! + with_capacity           3078890 octets ·      1 allocations ·   9.0 ms
```

- `texte + &format!(…)` ne recopie pas tout le texte à chaque ligne :
  `+` prend `texte` par valeur et ajoute à la fin, comme `push_str`. Les
  deux font **100 000 allocations** pour les `format!`, plus 18
  agrandissements du tampon, qui double à chaque fois.
- `writeln!` n'en fait plus que **20** : les agrandissements, et deux de
  plus pour les tout premiers.
- `with_capacity` n'en fait plus qu'**une**.

Le temps gagné est modeste, 25 % : l'allocateur est rapide pour de petites
chaînes de même taille, et le formatage des nombres coûte plus que les
allocations. Mais 100 000 allocations de moins, c'est aussi moins de
fragmentation et moins de contention quand plusieurs threads allouent. La
réservation exacte, elle, ne change plus rien au temps : 18 doublements
pour 3 Mo, c'est peu.

## Des slugs pour les adresses

Chaque produit a une adresse : `/produits/theiere-en-fonte-1-2-l`. Le
**slug** se calcule en décomposant le texte (NFD), en retirant les marques
combinantes (les accents), et en ne gardant que des lettres et des chiffres
ASCII ([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/texte/src/lib.rs)) :

```rust
pub fn slug(libelle: &str) -> String {
    let mut slug = String::with_capacity(libelle.len());
    for c in libelle.nfd().filter(|c| !is_combining_mark(*c)) {
        match c {
            'a'..='z' | '0'..='9' => slug.push(c),
            'A'..='Z' => slug.push(c.to_ascii_lowercase()),
            'œ' | 'Œ' => slug.push_str("oe"),
            'æ' | 'Æ' => slug.push_str("ae"),
            'ß' => slug.push_str("ss"),
            _ => {
                if !slug.is_empty() && !slug.ends_with('-') {
                    slug.push('-');
                }
            }
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    slug
}
```

```text
-- slugs
   Théière en fonte, 1,2 L    → theiere-en-fonte-1-2-l
   Œuf à la coque             → oeuf-a-la-coque
   Café Éthiopie — 250 g      → cafe-ethiopie-250-g
     --Café--                 → cafe
```

NFD sépare « é » en « e » et accent : il suffit de retirer l'accent.
« Œ » et « ß » ne sont pas des lettres accentuées mais des lettres à part
entière : la décomposition ne les touche pas, et il faut les traiter.
Un libellé entièrement en japonais donnerait un slug vide : le catalogue
doit alors se rabattre sur la référence.

## Ce qu'il faut retenir du chapitre

- **Normaliser en NFC à l'entrée** : sinon deux « Café » identiques à
  l'œil sont différents pour `==`.
- **Trois unités** : l'octet (`len()`), le point de code (`char`), le
  graphème (`unicode-segmentation`). Tronquer ou inverser se fait par
  graphème.
- **Des octets deviennent une chaîne par `from_utf8`**, qui vérifie et
  dit où le texte cesse d'être valide.
- **La casse suit Unicode** : `ß` devient `SS`, la longueur change ;
  `eq_ignore_ascii_case` ne connaît que l'ASCII.
- **`Display` doit passer par `f.pad`** pour respecter largeur et
  alignement ; la largeur se compte en `char`, pas en colonnes :
  `unicode-width` pour un terminal.
- **`write!` dans une `String` plutôt que `format!` dans une boucle** :
  20 allocations au lieu de 100 018, 25 % de temps en moins.
