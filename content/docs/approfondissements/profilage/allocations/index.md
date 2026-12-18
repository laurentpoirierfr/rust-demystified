---
title: "V.8.2 Les allocations"
weight: 2
---

# V.8.2 Les allocations

## Compter avec dhat

Chaque `String` créée dans la boucle est une allocation sur le tas, puis
une libération. Une allocation coûte de quelques dizaines à quelques
centaines de nanosecondes, et disperse les données en mémoire. La crate
**dhat** remplace l'allocateur global le temps d'une mesure, et compte
tout ([`src/bin/allocations.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/profilage/src/bin/allocations.rs)) :

```rust
#[global_allocator]
static ALLOCATEUR: dhat::Alloc = dhat::Alloc;
```

```rust
        let avant = dhat::HeapStats::get();
```

Sortie du script [`demo.sh`](../mesurer/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- cargo run --release --bin allocations
   naif     200078 allocations,     22294288 octets alloués, 10 résultats
   rapide       16 allocations,      2097093 octets alloués, 10 résultats
```

200 078 allocations pour 50 000 produits : quatre par produit, et 22 Mo
alloués puis libérés pour une recherche. Le `format!`, puis
`to_lowercase`, qui construit une nouvelle chaîne en l'agrandissant au fur
et à mesure. Le même outil, en mode fichier, produit un rapport qui
remonte chaque allocation jusqu'à la ligne de code, à lire dans la
visionneuse DHAT de Valgrind.

## La version corrigée

```rust
pub fn rechercher<'a>(produits: &'a [Produit], requete: &str) -> Vec<&'a Produit> {
    let requete = requete.to_lowercase();
    let motif = Finder::new(&requete);
    let mut trouves: Vec<(usize, &Produit)> = produits
        .iter()
        .filter_map(|p| {
            let n = motif.find_iter(p.texte.as_bytes()).count();
            (n > 0).then_some((n, p))
        })
        .collect();
```

Trois changements, chacun suggéré par une mesure :

- **précalculer ce qui ne change pas** : le texte en minuscules est calculé
  une fois, à la création du produit :

  ```rust
            let texte = format!("{nom} {description}").to_lowercase();
  ```

  C'est un compromis : la mémoire du catalogue grossit d'un texte par
  produit, pour un calcul de moins par recherche ;
- **chercher sans allouer** : `memchr::memmem::Finder` prépare la
  recherche du mot une fois, puis parcourt les octets en place. Comme le
  texte et la requête sont en minuscules, l'expression régulière n'était
  pas nécessaire ;
- **ne trier que ce qu'on rend** : `select_nth_unstable_by` place les dix
  meilleurs en tête en temps linéaire, sans trier les autres, puis on ne
  trie que ces dix :

  ```rust
        trouves.select_nth_unstable_by(10, ordre);
        trouves.truncate(10);
  ```

Il reste 16 allocations : la requête en minuscules, le `Finder`, et le
vecteur des résultats qui double de taille en grandissant (les 2 Mo). On
pourrait les retirer aussi, mais le profil de la page précédente dit que ça
ne changerait presque rien. Un test vérifie que les deux versions rendent
**les mêmes dix produits** : une optimisation qui change le résultat est un
bogue.
