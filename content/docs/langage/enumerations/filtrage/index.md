---
title: "II.6.3 Le filtrage par motif"
weight: 3
---

# II.6.3 Le filtrage par motif

Une énumération se lit par **filtrage par motif** : on ne peut atteindre les
données d'une variante qu'après avoir vérifié qu'on est bien dans cette
variante. Le [chapitre II.2](../../expressions/filtrage/) a présenté `match` ;
voici ce qu'il fait des énumérations
([`src/bin/filtrage.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/enumerations/src/bin/filtrage.rs)).

## `match` qui lie les données

Le message envoyé au client dépend de l'état :

```rust
fn message(commande: &Commande) -> String {
    match &commande.etat {
        Etat::EnAttente => "en attente de paiement".to_string(),
        Etat::Payee { .. } => "payée, en préparation".to_string(),
        Etat::Expediee { suivi, .. } => format!("expédiée, suivi {suivi}"),
        Etat::Annulee { motif } if motif == "rupture" => {
            "annulée : produit en rupture, remboursée".to_string()
        }
        Etat::Annulee { motif } => format!("annulée ({motif})"),
    }
}
```

- `Etat::Expediee { suivi, .. }` **lie** le champ `suivi` à une variable,
  utilisable dans la branche ; `..` ignore les autres champs.
- Le `match` porte sur `&commande.etat`, une référence : `suivi` et `motif`
  sont alors des références vers les chaînes de la commande, sans copie.
- Une garde, `if motif == "rupture"`, affine une variante.

## `@`, `let … else` et `matches!`

La remise dépend du total. Un motif peut tester un intervalle **et** lier la
valeur, avec `@` :

```rust
fn remise(total: Centimes) -> String {
    match total.0 {
        0..5_000 => "aucune".to_string(),
        t @ 5_000..10_000 => format!("5 % ({})", Centimes(t * 5 / 100)),
        t => format!("10 % ({})", Centimes(t / 10)),
    }
}
```

La référence de paiement n'existe que dans deux états. `let … else` filtre,
ou sort de la fonction :

```rust
fn paiement(commande: &Commande) -> Option<&str> {
    let (Etat::Payee { paiement } | Etat::Expediee { paiement, .. }) = &commande.etat else {
        return None;
    };
    Some(paiement)
}
```

Le motif `A | B` accepte l'une ou l'autre variante, à condition que les deux
lient les mêmes noms, avec le même type. Enfin, `matches!(valeur, motif)`
rend un booléen, et `if let` traite un seul cas :

```rust
let a_expedier = commandes
    .iter()
    .filter(|c| matches!(c.etat, Etat::Payee { .. }))
    .count();
if let Some(c) = commandes
    .iter()
    .find(|c| matches!(c.etat, Etat::Expediee { .. }))
{
    println!(
        "-- première commande expédiée : {}, {} à expédier",
        c.numero, a_expedier
    );
}
```

Sortie du script [`demo.sh`](../structures/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. le filtrage par motif
-- cargo run --bin filtrage
   1042 ·   34,90 € · remise aucune           · paiement —          · en attente de paiement
   1043 ·   60,60 € · remise 5 % (3,03 €)     · paiement PAY-1043   · payée, en préparation
   1044 ·  112,20 € · remise 10 % (11,22 €)   · paiement PAY-1044   · expédiée, suivi COLIS-1044
   1045 ·    2,00 € · remise aucune           · paiement —          · annulée : produit en rupture, remboursée
   1046 ·    6,50 € · remise aucune           · paiement —          · annulée (client)
-- première commande expédiée : 1044, 1 à expédier
```

## Un nouvel état

La boutique ajoute l'état `Remboursee`. Le compilateur signale chaque `match`
qui ne le traite pas
([`refus/nouvel_etat.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/enumerations/refus/nouvel_etat.rs)) :

```text
-- rustc --edition 2024 refus/nouvel_etat.rs
error[E0004]: non-exhaustive patterns: `&Etat::Remboursee { .. }` not covered
  --> refus/nouvel_etat.rs:12:11
   |
12 |     match etat {
   |           ^^^^ pattern `&Etat::Remboursee { .. }` not covered
…
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
16 ~         Etat::Annulee { motif } => format!("annulée ({motif})"),
17 ~         &Etat::Remboursee { .. } => todo!(),
```

Dans le modèle à booléens, ajouter un champ `remboursee: bool` ne ferait
échouer aucune compilation. Il faudrait retrouver à la main chaque endroit
qui teste `annulee`, et décider s'il doit aussi tester `remboursee`. Avec une
énumération, la liste de ces endroits est la liste des erreurs de
compilation.

> [!TIP]
> C'est pourquoi `message` nomme chaque variante au lieu de finir par
> `_ => …` : une branche `_` aurait attrapé `Remboursee` sans rien dire. Le
> `_` convient pour une énumération d'une autre crate marquée
> `#[non_exhaustive]`, qui annonce qu'elle pourra grandir ; le compilateur
> l'exige alors.

## Ce qu'il faut retenir du chapitre

- **Une structure, c'est « et » ; une énumération, c'est « ou ».** Chaque
  variante porte ses propres données.
- **Rendre les états impossibles impossibles à écrire.** Une commande
  expédiée sans paiement ne compile pas (E0063) ; le modèle à booléens
  l'accepte, parmi 60 combinaisons sans aucun sens.
- **Un nouveau type ne coûte rien et évite les confusions.** `Centimes(u32)`
  fait 4 octets, et ne se confond plus avec une quantité (E0308).
- **Une énumération a la taille de sa plus grande variante**, plus de quoi
  savoir laquelle est présente, souvent rien : `Option<&T>` a la taille
  d'un pointeur.
- **Le filtrage par motif est la seule façon de lire une variante.** `match`
  lie les données ; `if let`, `let … else` et `matches!` en sont des formes
  courtes.
- **Nommer les variantes plutôt que `_`.** Ajouter un état fait alors
  signaler par le compilateur chaque endroit à revoir (E0004).
