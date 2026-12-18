---
title: "V.10.3 Faire évoluer le contrat"
weight: 3
---

# V.10.3 Faire évoluer le contrat

## Le problème

Le serveur de stock et ses clients ne se déploient jamais en même temps.
Pendant une mise à jour, un client v1 parle à un serveur v2, et
inversement. Le programme [`evolution`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/grpc/src/bin/evolution.rs) code un
produit avec une version du message et le décode avec une autre. Les
messages sont déclarés directement en Rust, avec les attributs de prost,
pour voir les numéros :

```rust
struct ProduitV2 {
    #[prost(string, tag = "1")]
    reference: String,
    #[prost(uint64, tag = "2")]
    prix_centimes: u64,
    #[prost(string, tag = "3")]
    devise: String,
}
```

## Ce qui reste compatible

Sortie du script [`demo.sh`](../contrat/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- un serveur v2 envoie à un client v1 (champ ajouté)
   Ok(ProduitV1 { reference: "CAF-0042", prix_centimes: 3490 })
-- un serveur v1 envoie à un client v2
   Ok(ProduitV2 { reference: "CAF-0042", prix_centimes: 3490, devise: "" })
-- champs renommés, mêmes numéros
   Ok(ProduitRenomme { code: "CAF-0042", prix: 3490 })
```

- **Ajouter un champ**, avec un numéro neuf, est compatible dans les deux
  sens : l'ancien client ignore le champ qu'il ne connaît pas ; le nouveau
  reçoit la valeur par défaut. Le code doit donc prévoir une devise vide,
  et la traiter comme « EUR » pendant la transition.
- **Renommer un champ** ne change rien sur le réseau : les noms n'y sont
  pas. C'est l'inverse de JSON, où un renommage casse tous les clients.

## Ce qui casse

```text
-- prix devenu une chaîne, même numéro
   Err(DecodeError { description: UnexpectedWireType { actual: Varint, expected: LengthDelimited }, stack: [("ProduitPrixTexte", "prix_centimes")] })
```

**Changer le type** d'un champ casse le décodage. C'est la bonne
nouvelle : l'erreur est immédiate, et dit quel champ est en cause.

```text
-- prix renuméroté de 2 à 3
   Ok(ProduitRenumerote { reference: "CAF-0042", prix_centimes: 0 })
```

**Changer le numéro** d'un champ ne produit **aucune erreur** : l'ancien
champ 2 est ignoré comme un champ inconnu, et le nouveau champ 3, absent,
vaut 0. Un moulin à 0 centime, sans aucune trace dans les journaux. C'est
le piège principal de protobuf : le numéro d'un champ est définitif.

## Les règles

- Un numéro de champ ne change **jamais**, et ne se **réutilise** jamais :
  un champ supprimé laisse son numéro réservé dans le `.proto` :

  ```protobuf
  reserved 4;
  reserved "ancien_prix";
  ```

- On ajoute des champs, on n'en change pas le type ; un changement
  incompatible fait un nouveau paquet `v2`.
- Le code tolère les valeurs par défaut : un champ ajouté sera vide chez
  les anciens émetteurs.
- Un outil le vérifie en CI : `buf breaking` compare le `.proto` avec
  la version de la branche principale, et refuse un numéro changé.

## Ce qu'il faut retenir du chapitre

- **gRPC pour les échanges internes**, JSON et OpenAPI pour les API
  publiques : contrat strict, messages compacts, flux, délais.
- **Le contrat d'abord** : un `.proto`, compilé en Rust par
  `tonic-prost-build` (et protox, sans `protoc`).
- **Protobuf est compact** : 15 octets contre 60 en JSON, des numéros de
  champ au lieu des noms, des entiers en varint, rien pour une valeur par
  défaut.
- **Des statuts gRPC**, pas des codes HTTP ; le client décide de
  réessayer d'après eux.
- **Un délai se propage** au serveur, et à toute la chaîne d'appels.
- **Des flux dans les deux sens** sur une seule connexion HTTP/2.
- **Un numéro de champ est définitif** : le renuméroter ne lève aucune
  erreur et donne un prix à 0.
