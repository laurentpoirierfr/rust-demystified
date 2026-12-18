---
title: "V.11.2 WebSocket"
weight: 2
---

# V.11.2 WebSocket

## Une connexion dans les deux sens

Une connexion **WebSocket** commence comme une requête HTTP, avec
l'en-tête `Upgrade: websocket` ; le serveur répond `101 Switching
Protocols`, et la connexion TCP devient un canal de messages dans les
deux sens, texte ou binaire. Sortie du script
[`demo.sh`](../sse/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- GET /ws : 101 Switching Protocols ("websocket")
```

Ici, le client choisit pendant la connexion les commandes qu'il suit, en
envoyant des messages JSON, décodés en une enum
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/temps-reel/src/lib.rs)) :

```rust
enum Demande {
    Suivre(u32),
    Oublier(u32),
}
```

## Une boucle, deux sources

Chaque connexion a sa tâche, qui attend **à la fois** un message du client
et un événement à diffuser, avec `tokio::select!` (chapitre III.5) :

```rust
            evenement = abonnement.recv() => match evenement {
                Ok(e) if suivies.contains(&e.commande) => {
```

Le client [`websocket`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/temps-reel/src/bin/websocket.rs) suit la commande 1001,
puis la 1002, puis oublie la 1001, pendant que l'entrepôt publie cinq
événements :

```text
   → {"suivre":1001}
   → {"suivre":1002}
   → {"oublier":1001}
   → {"annuler":1002}
-- reçu du serveur
   ← {"id":1,"commande":1001,"statut":"payée"}
   ← {"id":3,"commande":1002,"statut":"préparée"}
   ← {"id":5,"commande":1002,"statut":"expédiée"}
   ← demande invalide : unknown variant `annuler`, expected `suivre` or `oublier` at line 1 column 10
```

Le 2 (la commande 1002, pas encore suivie) et le 4 (la 1001, oubliée) ne
sont pas envoyés. Une demande inconnue reçoit une erreur, sans couper la
connexion.

## Ce que WebSocket ne fait pas pour vous

WebSocket est un canal brut. Tout ce que SSE ou HTTP donnaient sans effort
est à refaire :

- **pas de reprise** : une connexion coupée est perdue, avec les messages
  en vol. Le client doit se reconnecter lui-même et redemander l'état ;
- **pas d'identifiant d'événement** ni de `Last-Event-ID` : à ajouter
  dans les messages si on veut rattraper ;
- **pas de format** : il faut définir ses messages (ici du JSON), et un
  champ de type pour les distinguer ;
- **les proxys** et équilibreurs de charge doivent accepter la montée de
  protocole, et couper les connexions inactives : un ping régulier les
  maintient.

En échange : un vrai dialogue, avec peu de surcoût par message (2 à 14
octets d'en-tête de trame), et des données binaires. C'est le bon choix
pour un chat avec le service client, un tableau partagé entre
préparateurs, un jeu ; pas pour un simple suivi, où SSE suffit.
