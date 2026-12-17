---
title: "II.5.2 Les annotations"
weight: 2
---

# II.5.2 Les annotations

## E0106 : à quoi le résultat emprunte-t-il ?

Une fonction prend deux textes et rend le plus long
([`refus/sans_annotation.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/durees-de-vie/refus/sans_annotation.rs)).
Sortie du script [`demo.sh`](../survie/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. les annotations
-- rustc --edition 2024 refus/sans_annotation.rs
error[E0106]: missing lifetime specifier
 --> refus/sans_annotation.rs:3:35
  |
3 | fn plus_long(a: &str, b: &str) -> &str {
  |                 ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
3 | fn plus_long<'a>(a: &'a str, b: &'a str) -> &'a str {
  |             ++++     ++          ++          ++
```

L'appelant ne lit que la signature (voir la
[page précédente](../survie/)). Pour savoir combien de temps il peut garder le
résultat, il doit savoir à quoi celui-ci emprunte : à `a`, à `b`, ou aux
deux. Le corps de la fonction le dit, mais la signature, non.

## Ce que dit `'a`

La correction proposée nomme une durée de vie, `'a`, et l'attache aux trois
références. La ligne la plus chère de deux commandes suit le même modèle
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/durees-de-vie/src/lib.rs)) :

```rust
pub fn plus_chere<'a>(a: &'a Commande, b: &'a Commande) -> Option<&'a Ligne> {
    a.lignes.iter().chain(&b.lignes).max_by_key(|l| l.montant())
}
```

Elle se lit : « pour une durée `'a` pendant laquelle `a` et `b` sont tous
deux empruntés, le résultat est valable pendant `'a` ». Concrètement, le
résultat ne peut pas survivre à la **plus courte** des deux commandes.

Une annotation **décrit** une relation entre des références ; elle ne
**change** la durée de vie de rien. Elle ne prolonge pas une valeur, ne la
garde pas en mémoire, ne produit aucun code. Elle donne au compilateur ce
qu'il faut pour vérifier les appelants sans lire le corps, et pour vérifier
que le corps tient la promesse de la signature.

```text
-- cargo run --release --bin etiquettes
-- plus chère de 1042 et 1043 : Some("Café en grains")
-- premier produit de 1042 : Some("Moulin")
```

## L'élision : quand l'annotation est inutile

La plupart des fonctions qui rendent une référence n'ont pas d'annotation.
Le compilateur applique trois règles d'**élision**, qui couvrent les cas
sans ambiguïté :

1. chaque référence en paramètre reçoit sa propre durée de vie ;
2. s'il n'y a **qu'une** référence en paramètre, le résultat emprunte à
   celle-là ;
3. dans une méthode, si l'un des paramètres est `&self` ou `&mut self`, le
   résultat emprunte à `self`.

Ainsi, `premier_produit` n'a besoin de rien :

```rust
pub fn premier_produit(commande: &Commande) -> Option<&str> {
    commande.lignes.first().map(|l| l.produit.as_str())
}
```

Une seule référence en entrée : le résultat lui emprunte (règle 2). La
signature complète, `fn premier_produit<'a>(commande: &'a Commande) ->
Option<&'a str>`, serait acceptée aussi, mais n'apprendrait rien de plus au
lecteur. `plus_chere` a deux références en entrée et n'est pas une méthode :
aucune règle ne s'applique, d'où E0106.

> [!TIP]
> Une annotation demandée par le compilateur est souvent une question de
> conception : « ce résultat dépend-il vraiment des deux paramètres ? ». Si
> la réponse est « d'un seul », une annotation sur lui seul
> (`fn f<'a>(a: &'a str, b: &str) -> &'a str`) laisse l'appelant libérer
> `b` plus tôt.
