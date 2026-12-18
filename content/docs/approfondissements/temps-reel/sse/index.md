---
title: "V.11.1 Server-Sent Events"
weight: 1
---

# V.11.1 Server-Sent Events

## Un flux texte sur HTTP

Avec **Server-Sent Events** (SSE), le navigateur fait une requête GET
ordinaire, et le serveur ne la termine jamais : il écrit un événement à
chaque changement. Côté navigateur, trois lignes suffisent :

```javascript
const source = new EventSource("/evenements");
source.addEventListener("statut", (e) => afficher(JSON.parse(e.data)));
```

Avec axum, la route rend un `Sse` construit sur un `Stream`
d'événements ([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/temps-reel/src/lib.rs)) :

```rust
fn vers_sse(e: &Evenement) -> Event {
    Event::default()
        .id(e.id.to_string())
        .event("statut")
        .json_data(e)
        .unwrap()
}
```

Le programme [`sse`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/temps-reel/src/bin/sse.rs) lit le flux brut, tel qu'il
passe sur le réseau. Sortie du script [`demo.sh`](demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- GET /evenements : 200 OK, content-type "text/event-stream"
   | id: 1
   | event: statut
   | data: {"id":1,"commande":1001,"statut":"payée"}
   |
   | id: 2
   | event: statut
   | data: {"id":2,"commande":1001,"statut":"préparée"}
   |
```

Le format tient en quatre mots-clés : `id`, `event`, `data` et une
ligne vide pour finir l'événement. Rien à installer : c'est du HTTP, qui
passe les proxys, la compression, l'authentification par cookie et
HTTP/2, où des dizaines de flux partagent une connexion. Le serveur envoie
aussi un commentaire toutes les 15 secondes (`KeepAlive`), pour qu'un
proxy ne coupe pas une connexion qu'il croirait inactive.

## La reprise après une coupure

Si la connexion tombe, `EventSource` se reconnecte tout seul, et envoie
l'en-tête `Last-Event-ID` avec l'identifiant du dernier événement reçu.
Au serveur de rattraper ce qui a été manqué :

```text
-- le client se déconnecte après l'événement 3 ; deux événements passent sans lui
-- reconnexion avec Last-Event-ID: 3
   | id: 4
   | event: statut
   | data: {"id":4,"commande":1001,"statut":"en livraison"}
   |
   | id: 5
   | event: statut
   | data: {"id":5,"commande":1002,"statut":"payée"}
   |
   | id: 6
   | event: statut
   | data: {"id":6,"commande":1001,"statut":"livrée"}
   |
```

Les événements 4 et 5, publiés pendant la coupure, sont rejoués depuis
l'historique ; le 6 arrive en direct. Le serveur garde les 100 derniers
événements, et prend l'historique **et** l'abonnement sous le même verrou :

```rust
    fn reprendre(&self, apres: u64) -> (Vec<Evenement>, broadcast::Receiver<Evenement>) {
        let historique = self.historique.lock().unwrap();
        let manques = historique
            .iter()
            .filter(|e| e.id > apres)
            .cloned()
            .collect();
        (manques, self.diffusion.subscribe())
    }
```

Sans ce verrou commun, un événement publié entre la lecture de
l'historique et l'abonnement serait perdu ; s'abonner d'abord le ferait
recevoir deux fois. Le flux renvoyé enchaîne le rattrapage et le direct :

```rust
    Sse::new(rattrapage.chain(direct))
```

Un client absent plus longtemps que l'historique ne peut pas tout
rattraper : il doit recharger l'état complet de ses commandes, par l'API
ordinaire. C'est la même règle que pour le flux d'événements d'une file de
messages (chapitre V.12).

## Les limites de SSE

SSE va dans **un seul sens**, du serveur vers le client : pour changer
d'abonnement, le client fait une autre requête HTTP. Il ne transporte que
du texte UTF-8. Et en HTTP/1.1, un navigateur n'ouvre que six connexions
par domaine : six onglets ouverts sur la boutique épuisent la limite, ce
qui n'arrive plus en HTTP/2. Pour le suivi de commande, aucune de ces
limites ne gêne : SSE est le bon choix par défaut.
