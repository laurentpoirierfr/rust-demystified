---
title: "V.10.2 Appels unaires et flux"
weight: 2
---

# V.10.2 Appels unaires et flux

## Le serveur

Le serveur implémente le trait généré ; chaque méthode reçoit une
`Request` et rend une `Response` ou un `Status`
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/grpc/src/lib.rs)) :

```rust
    async fn consulter(
        &self,
        requete: Request<ConsulterRequete>,
    ) -> Result<Response<Niveau>, Status> {
        let reference = requete.into_inner().reference;
        if reference.is_empty() {
            return Err(Status::invalid_argument("référence vide"));
        }
```

```rust
        self.niveau(&reference)
            .map(Response::new)
            .ok_or_else(|| Status::not_found(format!("produit {reference} inconnu")))
```

Le programme [`scenario`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/grpc/src/bin/scenario.rs) démarre le serveur et
un client dans le même processus, reliés par une vraie connexion HTTP/2
locale :

```rust
        Server::builder()
            .add_service(StockServer::new(service))
```

## Statuts

gRPC a sa propre liste de **statuts**, 17 codes de `Ok` à
`Unauthenticated`, au lieu des codes HTTP.
Sortie du script [`demo.sh`](../contrat/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- appels unaires : Consulter
   CAF-0042  → Niveau { reference: "CAF-0042", disponible: 1, prix_centimes: 3490 }
   THE-0001  → NotFound : produit THE-0001 inconnu
             → InvalidArgument : référence vide
```

`NotFound`, `InvalidArgument`, `FailedPrecondition`,
`Unavailable`… Le client décide d'après le code : `Unavailable` se
réessaie, `InvalidArgument` jamais. La réponse HTTP, elle, vaut 200 dans
tous les cas : le statut gRPC voyage dans un en-tête de fin de réponse
(`grpc-status`).

## Un délai qui se propage

Le client fixe un **délai** à l'appel, et le service appelé est lent :

```rust
    requete.set_timeout(Duration::from_millis(100));
```

```text
   LENT-0001, délai 100 ms → Cancelled : Timeout expired (après ~100 ms)
```

Le délai voyage avec la requête, dans l'en-tête `grpc-timeout` : le
**serveur** l'applique aussi, et abandonne le travail au bout de 100 ms au
lieu de poursuivre 500 ms pour un client qui n'attend plus. Un service qui
en appelle un autre lui transmet le délai restant : toute la chaîne
s'arrête à temps. Le code rendu par tonic côté serveur est `Cancelled` ;
la norme gRPC prévoit `DeadlineExceeded` quand c'est le client qui
constate l'expiration : un client prudent traite les deux de la même
façon.

## Des flux dans les deux sens

HTTP/2 multiplexe plusieurs flux sur une connexion, dans les deux sens.
gRPC en tire trois formes d'appel en plus de l'appel unaire : flux du
serveur, flux du client, et flux dans les deux sens. Ici, un client suit
deux produits (`Suivre`, flux serveur) pendant qu'un autre envoie cinq
réservations (`Reserver`, flux client) :

```rust
        while let Some(reservation) = flux.message().await? {
```

```text
-- flux serveur (Suivre) et flux client (Reserver), en même temps
   Reserver, 5 réservations envoyées en flux → Bilan { acceptees: 3, refusees: 2 }
   Suivre ← CAF-0042 : 1 disponibles
   Suivre ← FIL-0007 : 500 disponibles
   Suivre ← CAF-0042 : 0 disponibles
   Suivre ← FIL-0007 : 490 disponibles
   Suivre ← FIL-0007 : 485 disponibles
```

Le suivi reçoit d'abord les niveaux actuels, puis chaque changement, au
moment où il se produit : le dernier moulin parti, puis deux lots de
filtres. Les deux réservations impossibles (un second moulin, 600
filtres) ne produisent rien. Côté serveur, un flux est un `Stream` de
Tokio :

```rust
    type SuivreStream = Pin<Box<dyn Stream<Item = Result<Niveau, Status>> + Send>>;
```

Quand le client se déconnecte, l'envoi suivant échoue, et la tâche qui
alimentait le flux s'arrête. Le chapitre V.11 fera la même chose vers un
navigateur, qui ne parle pas gRPC.
