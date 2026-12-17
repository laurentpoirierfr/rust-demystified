---
title: "II.13.3 Canaux et compteurs"
weight: 3
---

# II.13.3 Canaux et compteurs

## Trois caisses, un préparateur

« Ne communiquez pas en partageant la mémoire ; partagez la mémoire en
communiquant » : le principe de Go s'applique aussi en Rust. Un canal
`mpsc` (*multiple producers, single consumer*) a des émetteurs qui se
clonent, et un seul récepteur
([`src/bin/commandes.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/concurrence/src/bin/commandes.rs)) :

```rust
    let (envoi, reception) = mpsc::channel::<Commande>();

    let caisses: Vec<_> = (1..=3)
        .map(|caisse| {
            let envoi = envoi.clone();
            thread::spawn(move || {
                for numero in 1..=4 {
                    let commande = Commande {
                        caisse,
                        numero,
                        centimes: 1000 * caisse + numero,
                    };
                    envoi.send(commande).unwrap();
                    // Après send, la commande appartient au préparateur.
                }
            })
        })
        .collect();
    drop(envoi); // sinon le canal resterait ouvert, et le préparateur attendrait
```

Le préparateur parcourt le récepteur avec `for` ; la boucle s'arrête quand
tous les émetteurs ont été détruits. D'où le `drop(envoi)` : l'émetteur
d'origine, gardé par `main`, laisserait le canal ouvert pour toujours. Sortie
du script [`demo.sh`](../threads/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 3. canaux et compteurs
-- cargo run --release --bin commandes
-- commandes reçues par caisse : [4, 4, 4]
-- total : 24030 centimes
-- canal borné à 2 : reçus [1, 2, 3, 4, 5]
```

`sync_channel(2)` crée un canal **borné** : quand deux valeurs attendent,
`send` bloque jusqu'à ce que le récepteur en prenne une. C'est le canal avec
tampon de Go, et le moyen de ne pas laisser un producteur rapide remplir la
mémoire.

## Envoyer, c'est céder

`send` prend la valeur, et avec elle sa propriété. L'envoyeur ne peut plus y
toucher :

```text
-- rustc --edition 2024 refus/envoye.rs
error[E0382]: borrow of moved value: `commande`
 --> refus/envoye.rs:8:26
  |
6 |     let commande = String::from("Moulin");
  |         -------- move occurs because `commande` has type `String`, which does not implement the `Copy` trait
7 |     envoi.send(commande).unwrap();
  |                -------- value moved here
8 |     println!("envoyée : {commande}");
  |                          ^^^^^^^^ value borrowed here after move
```

En Go, on peut envoyer un pointeur dans un canal et continuer à écrire à
travers lui : une course aux données que le compilateur laisse passer. En
Rust, la possession passe avec le message.

## Compter 8 millions de ventes : quatre façons

Huit threads comptent chacun un million de ventes dans un total commun
([`src/bin/compteurs.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/concurrence/src/bin/compteurs.rs)) :
avec un `Mutex<u64>`, un `AtomicU64`, un canal vers un thread qui
additionne, ou un compteur local par thread, additionné à la fin.

```rust
fn atomique() -> u64 {
    let total = AtomicU64::new(0);
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                for v in 0..VENTES {
                    total.fetch_add(black_box(v) % 7, Ordering::Relaxed);
                }
            });
        }
    });
    total.into_inner()
}
```

```rust
fn local() -> u64 {
    thread::scope(|s| {
        let parts: Vec<_> = (0..THREADS)
            .map(|_| s.spawn(|| (0..VENTES).map(|v| black_box(v) % 7).sum::<u64>()))
            .collect();
        parts.into_iter().map(|p| p.join().unwrap()).sum()
    })
}
```

Meilleur de 5 passages, deux exécutions :

```text
-- cargo run --release --bin compteurs
-- 8 threads × 1000000 ventes
   Mutex<u64>                   total 23999976 ·   726.7 ms
   AtomicU64                    total 23999976 ·   167.9 ms
   canal mpsc                   total 23999976 ·   962.6 ms
   compteurs locaux, puis somme total 23999976 ·     1.8 ms
-- cargo run --release --bin compteurs
-- 8 threads × 1000000 ventes
   Mutex<u64>                   total 23999976 ·   659.2 ms
   AtomicU64                    total 23999976 ·   180.9 ms
   canal mpsc                   total 23999976 ·  1011.0 ms
   compteurs locaux, puis somme total 23999976 ·     1.9 ms
```

| 8 millions d'additions, 8 threads | Temps | Rapport |
|---|---|---|
| compteurs locaux, puis somme | 1,8 à 1,9 ms | 1 |
| `AtomicU64` | 168 à 181 ms | ≈ 95 |
| `Mutex<u64>` | 659 à 727 ms | ≈ 370 |
| canal `mpsc` | 963 à 1 011 ms | ≈ 530 |

Les quatre versions sont correctes : le total est le même, et le
compilateur n'en aurait pas accepté une fausse. Leur coût n'a rien à voir :

- les **compteurs locaux** ne partagent rien pendant le calcul ; chaque
  thread travaille dans ses registres ;
- l'**atomique** fait passer la même ligne de cache d'un cœur à l'autre à
  chaque addition ;
- le **`Mutex`** ajoute la prise et le rendu du verrou, et des threads qui
  s'endorment quand il est pris ;
- le **canal** alloue et synchronise un message par vente, pour un seul
  thread qui additionne.

La leçon n'est pas « le canal est lent » : un canal qui transporte des
commandes entières, une par milliseconde, coûte un temps négligeable. C'est
qu'un état partagé modifié à chaque opération est le pire cas, quel que soit
l'outil. Le meilleur partage est celui qu'on évite : découper le travail,
puis réunir les résultats.

## Ce qu'il faut retenir du chapitre

- **`spawn` exige des données possédées** (`move`, E0373) ; **`scope`**
  permet d'emprunter, et `split_at_mut` d'écrire en parallèle sans verrou.
- **`Arc` partage, `Mutex` protège**, et la donnée est dans le verrou :
  impossible d'y toucher sans lui (E0594).
- **Pas de course aux données, mais des conditions de course** : un verrou
  rendu entre la lecture et l'écriture a vendu 8 moulins sur 1. La portée
  du verrou doit couvrir la transaction.
- **`Send` et `Sync`** disent ce qui peut changer de thread ou être partagé ;
  le compilateur les déduit.
- **Envoyer dans un canal, c'est céder la valeur** (E0382).
- **Ne pas partager est le plus rapide** : 1,9 ms en compteurs locaux,
  170 ms en atomique, 700 ms avec un `Mutex`, 1 s par un canal.
