---
title: "II.6.2 Les énumérations"
weight: 2
---

# II.6.2 Les énumérations

## Le modèle à booléens

Une commande est en attente, payée, expédiée ou annulée. Payée, elle a une
référence de paiement ; expédiée, un numéro de suivi ; annulée, un motif.
Sans énumération à données, on l'écrit souvent ainsi, en Go comme en Java
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/enumerations/src/lib.rs)) :

```rust
#[derive(Debug, Default)]
pub struct CommandePlate {
    pub payee: bool,
    pub expediee: bool,
    pub annulee: bool,
    pub paiement: Option<String>,
    pub suivi: Option<String>,
    pub motif: Option<String>,
}
```

Trois booléens et trois champs optionnels font 2³ × 2³ = 64 combinaisons.
Quatre seulement correspondent à un état de la commande. Le script [`demo.sh`](../structures/demo.sh)
construit l'une des autres. Sortie : [`resultats.txt`](resultats.txt).

```text
== 2. les énumérations : l'état d'une commande
-- cargo run --bin etats
-- avec des booléens et des Option : tout se construit
   payée false · expédiée true · annulée true · paiement None · suivi Some("COLIS-88")
```

Expédiée **et** annulée, sans avoir été payée. Rien ne l'interdit. Chaque
fonction qui lit une commande doit donc se demander quoi faire de ces
combinaisons, et chaque fonction qui en modifie une doit penser à mettre à
jour tous les champs ensemble.

## Le modèle à énumération

Une **énumération** dit qu'une valeur est l'**une** de ses variantes, et
chaque variante porte ses propres champs :

```rust
pub enum Etat {
    EnAttente,
    Payee { paiement: String },
    Expediee { paiement: String, suivi: String },
    Annulee { motif: String },
}
```

Il y a exactement quatre formes possibles, et chacune a exactement les
données qui lui correspondent. Une commande expédiée **a** une référence de
paiement : l'oublier ne compile pas
([`refus/etat_impossible.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/enumerations/refus/etat_impossible.rs)) :

```text
-- rustc --edition 2024 refus/etat_impossible.rs
error[E0063]: missing field `paiement` in initializer of `Etat`
 --> refus/etat_impossible.rs:9:16
  |
9 |     let etat = Etat::Expediee { suivi: "COLIS-88".to_string() };
  |                ^^^^^^^^^^^^^^ missing `paiement`
```

Et une commande en attente **n'a pas** de référence de paiement : il n'y a
pas de champ à laisser vide par erreur, ni de `None` à vérifier.

## Les transitions

Les changements d'état passent par des méthodes, qui n'acceptent que les
transitions prévues. Expédier n'est possible que depuis `Payee`, et la
référence de paiement passe dans le nouvel état :

```rust
pub fn expedier(&mut self, suivi: &str) -> Result<(), TransitionRefusee> {
    // mem::replace met provisoirement EnAttente à la place de l'état, et
    // rend l'ancien par valeur : sa référence de paiement est déplacée
    // dans le nouvel état, sans copie.
    match std::mem::replace(&mut self.etat, Etat::EnAttente) {
        Etat::Payee { paiement } => {
            self.etat = Etat::Expediee {
                paiement,
                suivi: suivi.to_string(),
            };
            Ok(())
        }
        autre => {
            let refus = TransitionRefusee {
                depuis: autre.nom(),
                vers: "expédiée",
            };
            self.etat = autre;
            Err(refus)
        }
    }
}
```

```text
-- avec une énumération : seules les transitions prévues
   commande 1042 : en attente · 36,90 €
   expedier("COLIS-88")   → refusé : impossible de passer de « en attente » à « expédiée »
   payer("PAY-7731")      → Payee { paiement: "PAY-7731" }
   expedier("COLIS-88")   → Expediee { paiement: "PAY-7731", suivi: "COLIS-88" }
   annuler("client")      → refusé : impossible de passer de « expédiée » à « annulée »
```

Une transition refusée rend une erreur, et laisse l'état intact. Un test le
vérifie, à côté du cycle normal :

```text
-- cargo test
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

> [!NOTE]
> On peut aller plus loin : un type par état (`CommandePayee`,
> `CommandeExpediee`), et des transitions qui consomment l'ancien,
> `fn expedier(self, suivi: &str) -> CommandeExpediee`. Expédier une
> commande non payée devient alors une erreur de **compilation**, et non une
> erreur rendue à l'exécution. Ce motif, l'**état typé** (*typestate*),
> convient quand l'état est connu à la compilation ; quand il vient d'une
> base de données, l'énumération reste plus simple.

## Ce que cela coûte en mémoire

```text
-- cargo run --bin tailles
-- tailles en octets
   Centimes                     4   (u32 : 4)
   Couleur (3 variantes vides)  1
   String                      24
   Etat (énumération)          48
   CommandePlate (booléens)    80
-- Option : la valeur absente coûte-t-elle de la place ?
   u32 4  Option<u32> 8
   &Etat 8  Option<&Etat> 8
   Box<Etat> 8  Option<Box<Etat>> 8
   String 24  Option<String> 24
```

- `Centimes` occupe 4 octets, comme le `u32` qu'il enveloppe : le nouveau
  type ne coûte rien.
- Une énumération sans données, `Couleur`, tient sur un octet.
- `Etat` occupe 48 octets : la taille de sa plus grande variante,
  `Expediee`, avec ses deux `String`. Les variantes ne s'additionnent pas,
  elles partagent la même place. Le modèle à booléens, qui garde les trois
  champs à la fois, en prend 80.
- Il faut bien ranger quelque part **quelle** variante est présente. Pour
  `Option<u32>`, cela coûte 4 octets de plus. Pour `Option<&Etat>`,
  `Option<Box<Etat>>` et `Option<String>`, rien : une référence n'est jamais
  nulle, alors le compilateur utilise la valeur nulle pour représenter
  `None`. `Etat` profite d'une astuce semblable : il range sa variante dans
  des valeurs qu'un `String` ne peut jamais prendre.

`Option<&T>` a donc la taille d'un pointeur C qui peut être nul, mais le
compilateur oblige à traiter `None` avant d'utiliser la référence.
