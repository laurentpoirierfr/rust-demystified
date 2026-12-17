---
title: "II.3.3 Drop : la libération déterministe"
weight: 3
---

# II.3.3 `Drop` : la libération déterministe

## La réservation de stock

Quand le client passe au paiement, la boutique met de côté les produits de
son panier : une **réservation**. Si le paiement échoue, ou si le programme
abandonne en route, la réservation doit être rendue, sinon le stock reste
bloqué. En Rust, la réservation se rend **d'elle-même**, quand elle est
libérée
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/possession/src/lib.rs)) :

```rust
impl Drop for Reservation {
    fn drop(&mut self) {
        println!("   - libère  {} × {}", self.quantite, self.produit);
    }
}
```

`Drop::drop` est appelée automatiquement quand le propriétaire de la valeur
sort de sa portée. Ici, elle affiche ; dans la boutique, elle rendrait le
stock. C'est le même mécanisme qui libère le tampon d'un `Vec`, ferme un
fichier, ou déverrouille un `Mutex` : une ressource est liée à la durée de
vie d'une valeur. Le C++ appelle ce motif **RAII**.

## Quand, et dans quel ordre

Le programme
[`src/bin/reservation.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/possession/src/bin/reservation.rs)
crée des réservations dans quatre situations. Sortie du script
[`demo.sh`](../proprietaire/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 3. Drop
-- cargo run --release --bin reservation
-- un bloc
   + réserve 1 × Moulin
   + réserve 10 × Filtre
   … paiement en cours
   - libère  10 × Filtre
   - libère  1 × Moulin
-- fin du bloc passée
```

À la fin du bloc, les deux réservations sont libérées, dans l'**ordre
inverse** de leur création : la dernière créée peut dépendre des
précédentes, elle part donc la première. Le moment est connu à la lecture
du code : c'est l'accolade fermante. Rien n'attend un passage du
ramasse-miettes.

```text
-- drop() explicite : le paiement a échoué
   + réserve 2 × Tasse
   - libère  2 × Tasse
   (la suite ne garde pas la tasse)
```

`drop(tasse)` libère avant la fin du bloc. Ce n'est pas une fonction
spéciale : elle prend sa valeur par déplacement, et ne fait rien. La valeur
sort donc de sa portée à la fin de `drop`, et est libérée. Après l'appel,
`tasse` est déplacée : le compilateur refuse de l'utiliser, et il n'y a pas
de double libération possible.

```text
-- déplacée dans une fonction
   + réserve 3 × Thé vert
   + réserve 1 × Théière
   commande 1042 : 2 réservations prises en charge
   - libère  3 × Thé vert
   - libère  1 × Théière
-- retour dans main
```

Le vecteur de réservations a été déplacé dans `preparer` : c'est elle qui le
possède, et il est libéré à la fin de `preparer`, pas à la fin de `main`.
Un vecteur libère ses éléments dans l'ordre, du premier au dernier.

## Même en cas de panique

```text
-- une panique
   + réserve 5 × Café moulu

thread 'main' (…) panicked at possession/src/bin/reservation.rs:38:9:
service de paiement injoignable
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
   - libère  5 × Café moulu
   panique rattrapée : true
```

Une panique **déroule** la pile : chaque fonction quittée libère ses
valeurs, comme à une sortie normale. La réservation est rendue alors même que
le paiement a planté.

> [!WARNING]
> Avec `panic = "abort"`, comme dans le profil `distribution` du
> [chapitre I.6](../../../decouvrir/outils-cargo/construire/), une panique
> arrête le processus sur-le-champ, sans dérouler la pile ni appeler `drop`.
> Une ressource externe (une réservation en base, un fichier temporaire) ne
> doit donc pas compter sur `Drop` seul pour être rendue : la base doit
> aussi savoir expirer une réservation abandonnée.

`Drop` n'est pas non plus garanti dans tous les cas : `std::mem::forget`
oublie volontairement une valeur, et un cycle de compteurs de références
(chapitre II.12) peut ne jamais être libéré. Rust garantit la sécurité de
la mémoire, pas l'absence de fuite.

## Ce qu'il faut retenir du chapitre

- **Chaque valeur a un seul propriétaire.** Quand il sort de sa portée, la
  valeur est libérée : à un endroit précis, connu à la lecture du code.
- **Passer une valeur, c'est la déplacer.** Le déplacement copie quelques
  octets de la pile, jamais le tas, et rend l'origine inutilisable :
  E0382 au lieu d'une double libération.
- **`Copy` copie, `Clone` duplique.** Un type `Copy` ne possède que ses
  octets ; `Clone` est explicite, et son coût grandit avec les données :
  3,4 ms pour 100 000 lignes, contre moins de 20 ns pour un déplacement.
- **`Drop` rend les ressources, même en cas de panique**, dans l'ordre
  inverse de création. Mais pas avec `panic = "abort"`, ni après un
  `mem::forget` : une ressource externe doit aussi expirer d'elle-même.
- **La signature dit ce qui arrive à une valeur** : prise (`T`), lue (`&T`)
  ou modifiée (`&mut T`).
