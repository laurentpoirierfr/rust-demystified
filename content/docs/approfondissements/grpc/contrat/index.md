---
title: "V.10.1 Le contrat et le format binaire"
weight: 1
---

# V.10.1 Le contrat et le format binaire

## Le fichier `.proto`

En gRPC, le contrat s'écrit **d'abord**, dans le langage de description de
Protocol Buffers, et le code s'en déduit, pour chaque langage
([`proto/boutique/stock/v1/stock.proto`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/grpc/proto/boutique/stock/v1/stock.proto)) :

```protobuf
service Stock {
  // Le niveau de stock d'un produit.
  rpc Consulter(ConsulterRequete) returns (Niveau);
  // Les niveaux de plusieurs produits, envoyés à chaque changement.
  rpc Suivre(SuivreRequete) returns (stream Niveau);
  // Des réservations envoyées en flux, un bilan à la fin.
  rpc Reserver(stream Reservation) returns (Bilan);
}

message Niveau {
  string reference = 1;
  uint32 disponible = 2;
  uint64 prix_centimes = 3;
}
```

Chaque champ a un **numéro** : c'est lui, et non le nom, qui circule sur
le réseau. Le paquet porte une version (`boutique.stock.v1`) : une
version incompatible deviendra `v2`, servie à côté de `v1` le temps de
migrer les clients.

## Le code généré

Le fichier `build.rs` compile le contrat à chaque modification. Il faut
d'habitude installer `protoc`, le compilateur de Google ; la crate
**protox**, un compilateur protobuf écrit en Rust, s'en passe
([`build.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/grpc/build.rs)) :

```rust
    let descripteurs = protox::compile(["boutique/stock/v1/stock.proto"], ["proto"])?;
    tonic_prost_build::configure()
        .type_attribute(".", "#[derive(serde::Serialize)]")
        .compile_fds(descripteurs)?;
```

Le code généré contient une structure Rust par message, un **trait**
`Stock` que le serveur implémente, et un client `StockClient` avec une
méthode par appel. Un champ renommé dans le `.proto` est une erreur de
compilation, côté serveur comme côté client. Le `derive(Serialize)`
ajouté sert seulement à comparer avec JSON.

## Un message, octet par octet

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- Niveau { CAF-0042, 1 disponible, 3490 centimes }
   protobuf 15 octets : 0a 08 43 41 46 2d 30 30 34 32 10 01 18 a2 1b
   JSON     60 octets : {"reference":"CAF-0042","disponible":1,"prix_centimes":3490}
```

Chaque champ commence par un octet qui combine son numéro et son type de
codage :

| Octets | Signification |
|---|---|
| `0a` | champ 1, longueur préfixée (`1 << 3 \| 2`) |
| `08` | 8 octets suivent |
| `43 41 46 2d 30 30 34 32` | `CAF-0042` |
| `10 01` | champ 2, entier variable (`2 << 3 \| 0`) : 1 |
| `18 a2 1b` | champ 3, entier variable : 3490 = 0x22 + 0x1b × 128 |

Les entiers sont codés en **varint** : 7 bits par octet, le huitième dit
si un octet suit. 1 tient en un octet, 3490 en deux. Aucun nom de champ,
aucune accolade, aucun guillemet.

```text
-- Niveau { CAF-0042, 0 disponible, 3490 centimes }
   protobuf 13 octets : 0a 08 43 41 46 2d 30 30 34 32 18 a2 1b
```

Un champ à sa **valeur par défaut** (0, chaîne vide) n'est pas envoyé du
tout. Conséquence : en proto3, le destinataire ne distingue pas « 0
disponible » de « champ absent ». Quand la différence compte, le champ se
déclare `optional`, et devient un `Option<u32>` en Rust.

```text
-- 1000 niveaux : protobuf 16960 octets, JSON 62899 octets (3.7 fois plus)
```

Avec gzip, l'écart se réduit ; le vrai gain est ailleurs : pas
d'analyse de texte, pas de nombres écrits en décimal, et un contrat qui
ne se discute pas.
