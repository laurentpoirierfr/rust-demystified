---
title: "V.12.1 NATS et JetStream"
weight: 1
---

# V.12.1 NATS et JetStream

## Publier et s'abonner

NATS est un serveur de messages léger, écrit en Go, qui tient dans un
binaire de quelques méga-octets. Un message est publié sur un **sujet**
(`commandes.1001.creee`) ; un abonné s'inscrit à un sujet ou à un motif
(`commandes.*.creee`, `commandes.>`). L'émetteur ne connaît pas ses
destinataires. En Rust, le client officiel est **async-nats**
([`src/bin/livraison.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evenementiel/src/bin/livraison.rs)). Sortie du script
[`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- NATS de base : 3 messages publiés, un abonné présent, un abonné arrivé après
   abonné présent : 3 reçus ; abonné arrivé après : 0 reçu
```

NATS de base livre **au plus une fois**, et seulement aux abonnés
présents : rien n'est gardé. C'est parfait pour ce qui se périme vite (une
consultation de fiche pour des statistiques en direct, un signal « cache
invalidé »), et inacceptable pour une commande.

## JetStream : un flux persistant

**JetStream** ajoute des **flux** : des journaux persistants, qui
enregistrent tous les messages de certains sujets, et des
**consommateurs** durables, qui se souviennent de ce qu'ils ont lu.

```text
-- JetStream : les mêmes 3 messages, gardés dans un flux
   publié, accusé de réception : séquence 1
   publié, accusé de réception : séquence 2
   publié, accusé de réception : séquence 3
   consommateur créé après coup : commandes.1001.creee "CAF-0042"
   consommateur créé après coup : commandes.1002.creee "FIL-0007"
   consommateur créé après coup : commandes.1003.creee "THE-0001"
```

L'émetteur reçoit un **accusé** avec le numéro de séquence : le message
est stocké. Le consommateur `facturation`, créé après les publications,
les reçoit toutes : un nouveau service peut relire l'historique. Le
consommateur est **durable** : s'il redémarre, il reprend après le
dernier message acquitté.

```rust
    let facturation = flux
        .create_consumer(pull::Config {
            durable_name: Some("facturation".into()),
            ack_policy: AckPolicy::Explicit,
            ack_wait: Duration::from_secs(1),
            ..Default::default()
        })
        .await?;
```

## Acquitter, ou recevoir encore

Chaque message doit être **acquitté** une fois traité. Sans acquittement
dans le délai (`ack_wait`), JetStream considère que le consommateur a
planté, et relivre :

```text
-- un message reçu mais jamais acquitté (le consommateur plante)
   livraison n° 1 de commandes.1004.creee, pas d'acquittement
   livraison n° 2 de commandes.1004.creee, après le délai d'acquittement (1 s)
```

C'est la livraison **au moins une fois** : aucun message n'est perdu, mais
un message peut arriver deux fois. Le consommateur acquitte **après** son
traitement ; s'il plante entre les deux, le traitement sera refait. La
page 3 en tire les conséquences.

## Dédoublonner à la publication

Le même problème existe à l'envoi : l'émetteur publie, le flux enregistre,
mais l'accusé se perd. L'émetteur réessaie, et le message est stocké deux
fois… sauf s'il porte un identifiant :

```text
-- publier deux fois avec le même Nats-Msg-Id (une nouvelle tentative après un accusé perdu)
   séquence 5, doublon : false
   séquence 5, doublon : true
   messages dans le flux : 5
```

JetStream se souvient des identifiants pendant une fenêtre (ici 2
minutes) et reconnaît la seconde publication. Un identifiant **stable**,
tiré de l'événement (`commande-1005`), et non un nombre aléatoire tiré à
chaque tentative : c'est l'en-tête `Idempotency-Key` du chapitre III.6,
appliqué aux messages.
