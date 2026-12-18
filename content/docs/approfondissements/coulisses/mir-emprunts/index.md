---
title: "V.9.3 Le MIR et le vérificateur d'emprunts"
weight: 3
---

# V.9.3 Le MIR et le vérificateur d'emprunts

## Les étapes de la compilation

rustc ne passe pas directement du texte au code machine. Il construit un
arbre de syntaxe, retire le sucre syntaxique (HIR), vérifie les types,
puis produit le **MIR** (*Mid-level Intermediate Representation*) : un
graphe de blocs d'instructions simples, sans `for`, sans `?`, sans
`match` imbriqué. C'est sur le MIR que travaillent le **vérificateur
d'emprunts**, les premières optimisations, et Miri (chapitre II.17). Enfin,
le MIR est traduit pour LLVM, qui produit le code machine.

## Ce que devient `?`

```rust
pub fn quantite(texte: &str) -> Result<u32, ParseIntError> {
    let q: u32 = texte.parse()?;
    Ok(q + 1)
}
```

`rustc --emit=mir` affiche le MIR
([`rustc/desucrage.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/coulisses/rustc/desucrage.rs)). Sortie du script
[`demo.sh`](../memoire/demo.sh) : [`resultats.txt`](resultats.txt) ;
les accolades fermantes sont retirées.

```text
       bb0: {
           _3 = core::str::<impl str>::parse::<u32>(copy _1) -> [return: bb1, unwind continue];
       bb1: {
           _2 = <Result<u32, ParseIntError> as Try>::branch(move _3) -> [return: bb2, unwind continue];
       bb2: {
           _4 = discriminant(_2);
           switchInt(move _4) -> [0: bb4, 1: bb5, otherwise: bb3];
```

```text
       bb4: {
           _6 = copy ((_2 as Continue).0: u32);
           _8 = AddWithOverflow(copy _6, const 1_u32);
           assert(!move (_8.1: bool), "attempt to compute `{} + {}`, which would overflow", copy _6, const 1_u32) -> [success: bb6, unwind continue];
       bb5: {
           _5 = move ((_2 as Break).0: std::result::Result<!, std::num::ParseIntError>);
           _0 = <Result<u32, ParseIntError> as FromResidual<Result<!, ParseIntError>>>::from_residual(copy _5) -> [return: bb7, unwind continue];
```

Le `?` est devenu un appel à `Try::branch`, qui rend `Continue(valeur)`
ou `Break(erreur)`, puis un aiguillage : on continue avec la valeur
(`bb4`), ou on rend l'erreur convertie par `FromResidual` (`bb5`),
celle qui appelle `From` pour changer de type d'erreur. Et `q + 1` est
devenu une addition **vérifiée** : en mode debug, un dépassement arrête le
programme (en release, la vérification disparaît). Chaque appel a aussi
une sortie `unwind`, le chemin suivi en cas de panique.

## Le vérificateur d'emprunts travaille sur le MIR

Parce qu'il travaille sur ce graphe, le vérificateur d'emprunts connaît
la **dernière utilisation** de chaque référence, et pas seulement la fin
de son bloc. C'est la vérification « non lexicale » (NLL) de l'édition
2018 :

```text
-- rustc rustc/nll.rs, puis exécution
   premier article : moulin
   2 articles
```

L'emprunt `premier` s'arrête à son dernier `println!`, avant l'ajout.
Utilisé **après** l'ajout, il est refusé, à raison : `push` peut
déplacer le contenu du vecteur et laisser `premier` pointer dans le
vide.

```text
-- rustc --edition 2024 refus/invalidation.rs
error[E0502]: cannot borrow `panier` as mutable because it is also borrowed as immutable
```

## Un refus à tort, et Polonius

Le vérificateur d'emprunts est **prudent** : il refuse tout ce qu'il ne
sait pas prouver correct, et donc quelques programmes corrects. Le cas le
plus connu est un cache :

```rust
fn obtenir_ou_inserer(cache: &mut HashMap<u32, String>, cle: u32) -> &String {
    if let Some(v) = cache.get(&cle) {
        return v;
    }
    cache.insert(cle, format!("produit {cle}"));
    cache.get(&cle).unwrap()
}
```

```text
-- rustc --edition 2024 refus/cache.rs
error[E0502]: cannot borrow `*cache` as mutable because it is also borrowed as immutable
…
6 |         return v;
  |                - returning this value requires that `*cache` is borrowed for `'1`
```

L'emprunt de `cache.get` n'est rendu qu'en cas de `Some` ; dans le cas
`None`, il est fini, et l'insertion est sans danger. Mais le
vérificateur actuel raisonne sur des **durées** : comme l'emprunt peut
être rendu, il doit durer jusqu'à la fin de la fonction, sur tous les
chemins. **Polonius**, son successeur en préparation, raisonne sur
l'**origine** de chaque emprunt, chemin par chemin :

```text
-- rustc +nightly -Zpolonius refus/cache.rs, puis exécution
   produit 42
   produit 42
```

Accepté, et correct. En attendant que Polonius arrive dans la version
stable, on contourne : tester avec `contains_key` puis faire l'appel, au
prix d'une recherche de plus, ou utiliser l'API `entry`, faite pour ce
cas :

```rust
cache.entry(cle).or_insert_with(|| format!("produit {cle}"))
```

## Ce qu'il faut retenir du chapitre

- **Le compilateur réordonne les champs** pour limiter le remplissage :
  16 octets au lieu de 24. `repr(C)` garde l'ordre, pour le C seulement.
- **Les niches rendent `Option` gratuit** pour les références, `Box`,
  `String`, `NonZero*`, `bool`, `char` et les enums ; pas pour un
  `u32`.
- **Une enum a la taille de sa plus grande variante** : mettre les très
  grandes dans un `Box`.
- **Un `&dyn Trait` fait deux mots** : la valeur et une vtable
  (destructeur, taille, alignement, méthodes). L'appel est indirect, et
  empêche l'intégration.
- **Le MIR est le Rust sans sucre** : `?` devient `Try::branch` et un
  aiguillage, `+` une addition vérifiée.
- **Le vérificateur d'emprunts est prudent** : NLL suit la dernière
  utilisation ; Polonius acceptera des cas corrects encore refusés, comme
  le cache.
- **Ces détails s'observent, ils ne se promettent pas** : sauf
  `repr(C)` et les niches documentées, aucun programme ne doit en dépendre.
