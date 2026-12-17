---
title: "III.5.2 Canaux et délais"
weight: 2
---

# III.5.2 Canaux et délais

## Quatre canaux

| Canal | Forme | Usage dans la boutique |
|---|---|---|
| `mpsc` | plusieurs émetteurs, un récepteur, une file | les commandes vers les préparateurs |
| `oneshot` | une seule valeur, une seule fois | la réponse à une commande |
| `watch` | la dernière valeur, lue par tous | la cadence de préparation, modifiable à chaud |
| `broadcast` | chaque valeur à tous les abonnés | les événements « commande expédiée » |

Ils sont asynchrones : `send` et `recv` attendent par `.await`, sans
bloquer le thread.

## Une file bornée

([`src/bin/preparation.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/tokio-boutique/src/bin/preparation.rs))
Les commandes vont aux trois préparateurs par un `mpsc` de **4 places** ;
chacune emporte un `oneshot` pour la réponse :

```rust
        let (repondre, reponse) = oneshot::channel();
        let debut = std::time::Instant::now();
        envoi
            .send(Commande {
                numero,
                articles: 1 + numero % 4,
                reponse: repondre,
            })
            .await
            .unwrap();
        attente_max = attente_max.max(debut.elapsed());
        reponses.push((numero, reponse));
```

Quand la file est pleine, `send(…).await` attend qu'une place se libère :
c'est la **contre-pression**. Le producteur ralentit au rythme des
consommateurs, au lieu d'accumuler les commandes en mémoire. Un canal
non borné (`unbounded_channel`) n'attend jamais, et cache un retard jusqu'à
épuiser la mémoire.

Chaque préparateur lit la cadence dans le `watch` avant chaque commande :

```rust
        let ms_par_article = *cadence.borrow();
```

Sortie du script [`demo.sh`](../taches/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. canaux et délais
-- cargo run --release --bin preparation
-- 30 ms : cadence passée à 5 ms par article
-- 90 ms : 20 commandes envoyées ; attente max pour envoyer : 20 ms (canal de 4 places)
-- 130 ms : 20 réponses à temps ; commandes par préparateur [6, 9, 5]
```

- L'envoi de 20 commandes prend 90 ms : la boucle a attendu jusqu'à 20 ms
  qu'une place se libère.
- Au bout de 30 ms, la cadence passe à 5 ms par article ; les préparateurs
  le voient à la commande suivante, sans redémarrage.
- La répartition (6, 9, 5) suit la durée des commandes : un préparateur
  libre prend la suivante. Elle reste la même d'une exécution à l'autre, car
  les durées sont fixées.

## Un délai pour chaque attente

```rust
        match timeout(Duration::from_millis(150), reponse).await {
            Ok(Ok(_)) => a_temps += 1,
            Ok(Err(_)) => println!("   commande {numero} : préparateur disparu"),
            Err(_) => println!("   commande {numero} : pas de réponse en 150 ms"),
        }
```

`timeout` enveloppe n'importe quel futur. Le résultat distingue trois cas :
la réponse, l'émetteur abandonné (le préparateur a paniqué : le `oneshot`
est fermé, l'attente ne dure pas éternellement), et le délai dépassé. Toute
attente d'un autre service mérite un délai : sans lui, un service lent rend
lents tous ceux qui l'attendent.

Quand `timeout` expire, il **abandonne** le futur : celui-ci ne reprendra
jamais. C'est l'annulation de Rust, et la page suivante en tire parti.
