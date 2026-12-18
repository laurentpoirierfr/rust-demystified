---
title: "V.11.3 Diffuser à beaucoup de clients"
weight: 3
---

# V.11.3 Diffuser à beaucoup de clients

## 1 000 connexions

Une connexion ouverte en permanence par client, c'est autant de
connexions à tenir. Avec Tokio, chaque connexion est une tâche, pas un
thread : quelques kilo-octets de pile au lieu de quelques méga-octets. Le
programme [`diffusion`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/temps-reel/src/bin/diffusion.rs) ouvre 1 000 connexions
WebSocket vers le serveur, dans le même processus, puis publie 10
événements. Sortie du script [`demo.sh`](../sse/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- 1000 connexions WebSocket ouvertes : 146304 Ko de plus en mémoire, 146 Ko par connexion (client et serveur)
-- 10 événements vers 1000 clients : 10000 réceptions, délai médian 9.2 ms, 99e centile 32.3 ms, maximum 44.2 ms
```

146 Ko par connexion, pour les deux bouts : l'essentiel est fait des
tampons de lecture et d'écriture de chaque côté, qui se règlent
(`WebSocketConfig`). Les 10 000 réceptions arrivent en 9 ms en médiane,
et toutes en moins de 50 ms, alors que les 1 000 clients tournent sur la
même machine que le serveur, et se disputent les mêmes 16 threads. Les
chiffres varient de quelques millisecondes d'un passage à l'autre.

Le canal de diffusion de Tokio (`broadcast`) ne copie pas l'événement
pour chaque abonné : il le garde une fois, et chaque abonné le clone à la
lecture. Le coût réel est l'écriture sur chaque socket, inévitable.

## L'abonné trop lent

Un canal de diffusion a une **capacité** : il garde les derniers
événements, pas tous. Un abonné qui ne lit pas assez vite (un client sur
un réseau mobile lent, dont la socket est pleine) ne peut pas bloquer les
autres. Que lui arrive-t-il ?

```text
-- un canal de diffusion de capacité 16, un abonné qui ne lit pas pendant 40 envois
   1re lecture : Err(Lagged(24))
   2e lecture  : Ok(25)
   puis 15 valeurs encore lisibles
```

Les 24 plus anciens sont écrasés, et la lecture suivante le **dit** :
`Lagged(24)`. L'abonné reprend au 25e. C'est le bon comportement pour un
système temps réel : ne jamais ralentir tout le monde pour le plus lent,
mais ne jamais perdre en silence. Le serveur transforme ce signal en
message pour le client :

```rust
            // Le client a pris trop de retard : il doit recharger l'état complet.
            Err(BroadcastStreamRecvError::Lagged(n)) => Event::default()
                .event("resynchroniser")
                .data(format!("{n} événements perdus")),
```

Le navigateur qui reçoit `resynchroniser` recharge l'état de ses
commandes par l'API, comme après une longue coupure.

## Plusieurs serveurs

Le canal de diffusion vit dans un processus. Avec trois instances du
service derrière un équilibreur de charge, un événement publié sur l'une
n'atteint pas les clients connectés aux deux autres. Il faut un relais
commun : un bus de messages (NATS, chapitre V.12), ou le
`LISTEN/NOTIFY` de PostgreSQL. Chaque instance s'y abonne et rediffuse à
ses propres clients.

## Ce qu'il faut retenir du chapitre

- **Pousser plutôt qu'interroger** : une connexion ouverte par client, et
  un message seulement quand quelque chose change.
- **SSE par défaut** : du texte sur HTTP, reconnexion automatique, et
  reprise avec `Last-Event-ID` si le serveur garde un historique.
- **Historique et abonnement sous le même verrou**, sinon un événement se
  perd ou arrive deux fois.
- **WebSocket pour un vrai dialogue** : deux sens, binaire possible, mais
  reprise, format et maintien de connexion à faire soi-même.
- **Une tâche par connexion** : 1 000 clients servis en 9 ms médianes, 146
  Ko par connexion.
- **Un abonné lent perd des événements, et le sait** (`Lagged`) : il se
  resynchronise au lieu de ralentir les autres.
- **Plusieurs instances** demandent un relais commun : NATS ou
  `LISTEN/NOTIFY`.
