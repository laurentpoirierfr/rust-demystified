---
title: "V.2.2 Des canaux entre threads"
weight: 2
---

# V.2.2 Des canaux entre threads

## Plusieurs consommateurs

Un million de commandes, quatre préparateurs. Avec `std::sync::mpsc`
(chapitre II.13), le canal a **un seul** récepteur : *multiple producer,
single consumer*. Pour que quatre threads y lisent, il faut partager le
récepteur derrière un `Mutex`. La crate `crossbeam-channel` fournit des
canaux *mpmc* : le récepteur se clone
([`src/bin/pipeline.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/concurrence-pratique/src/bin/pipeline.rs)).

```rust
        let poignees: Vec<_> = (0..PREPARATEURS)
            .map(|_| {
                let rx = rx.clone();
                s.spawn(move || rx.iter().fold(0u64, |somme, c| somme ^ travail(c, 50)))
            })
            .collect();
```

Sortie du script [`demo.sh`](../repartition/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. des canaux entre threads
-- cargo run --release --bin pipeline
-- 1000000 commandes, 4 préparateurs
   std::sync::mpsc + Arc<Mutex<Receiver>>    405.5 ms
   crossbeam_channel::bounded, rx.clone()    106.6 ms
```

Quatre fois plus vite. Derrière le `Mutex`, un préparateur qui attend une
commande **tient le verrou** pendant son attente, et les trois autres
attendent le verrou au lieu d'attendre le canal ; chaque réception paie en
plus un verrouillage. Le canal de crossbeam est conçu pour plusieurs
récepteurs.

La bibliothèque standard a un module `std::sync::mpmc`, mais il est
encore instable en Rust 1.100 (ticket #126840). Depuis Rust 1.67,
`std::sync::mpsc` est d'ailleurs une reprise du code de crossbeam ; seule
l'interface reste à un consommateur.

## La contre-pression

Un producteur rapide, un consommateur lent : 20 000 commandes.

```text
-- contre-pression : 20 000 commandes, un consommateur lent
   bounded(64)  au plus    64 en attente ; producteur terminé en   763.8 ms
   unbounded    au plus 19988 en attente ; producteur terminé en     0.5 ms
```

Avec un canal **non borné**, le producteur finit en une demi-milliseconde :
il a tout empilé, presque 20 000 commandes attendent en mémoire. Si le
producteur ne s'arrête jamais (un flux d'événements), la mémoire croît
jusqu'à l'arrêt du processus. Avec un canal **borné**, `send` bloque quand
le canal est plein : le producteur avance au rythme du consommateur. C'est
la **contre-pression**, et c'est presque toujours ce qu'on veut. La
capacité fixe le tampon qui absorbe les à-coups, pas le débit.

## Attendre sur plusieurs canaux

`select!` attend la première de plusieurs opérations prêtes, comme le
`select` de Go. Un préparateur reçoit les commandes urgentes et les
normales sur deux canaux :

```rust
        select! {
            recv(urgent) -> _ => urgentes += 1,
            recv(normal) -> _ => {}
        }
```

```text
-- select! : 1 000 urgentes et 1 000 normales en attente, 1 000 réceptions
   select!        : environ 50 % d'urgentes (au hasard)
   select_biased! : 1000 urgentes sur 1 000 (la première branche prête gagne)
   rien en 50 ms : délai atteint après 50 ms
```

Quand plusieurs branches sont prêtes, `select!` en choisit une **au
hasard**, pour qu'aucun canal ne soit affamé ; l'ordre d'écriture ne donne
aucune priorité. `select_biased!` prend la première branche prête : une
vraie priorité, au risque de ne jamais servir les normales si les urgentes
ne tarissent pas. Le canal `after(durée)` reçoit un message après le
délai : une branche de plus suffit pour une attente bornée.

> **En première approche**, le premier essai de cette démonstration
> réutilisait les canaux du `select!` pour le `select_biased!`, et
> trouvait 509 urgentes sur 1 000 : il n'en restait que 509. Un résultat
> surprenant est d'abord un bogue du banc.
