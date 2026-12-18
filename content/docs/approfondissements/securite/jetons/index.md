---
title: "V.6.2 Des jetons signés"
weight: 2
---

# V.6.2 Des jetons signés

## OpenID Connect en deux phrases

La boutique ne gère pas elle-même la connexion de ses clients : elle la
délègue à un **fournisseur d'identité** (Keycloak, Auth0, Entra ID…), selon
le protocole OpenID Connect. Après la connexion, le fournisseur remet au
client un **jeton d'accès** : un JWT signé, que le client présente à chaque
appel de l'API dans l'en-tête `Authorization: Bearer …`.

L'API ne rappelle pas le fournisseur à chaque requête : elle vérifie la
signature avec la **clé publique** du fournisseur, publiée à une adresse
connue (le JWKS, `/.well-known/jwks.json`). La démonstration simule le
fournisseur : une clé ECDSA P-256, un petit serveur axum qui publie sa clé
publique, et l'API qui la télécharge
([`src/bin/jetons.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/securite/src/bin/jetons.rs)). Sortie du script
[`demo.sh`](../mots-de-passe/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 2. des jetons signés
-- cargo run --release --bin jetons
-- JWKS du fournisseur : 1 clé, kid "cle-2026-12", algorithme ES256
-- un jeton : 313 octets, en trois parties de 63, 162 et 86 caractères
   en-tête décodé : {"typ":"JWT","alg":"ES256","kid":"cle-2026-12"}
```

Un JWT a trois parties en base64 : l'en-tête (algorithme, identifiant de
clé), la charge (les **revendications** : émetteur, audience, sujet,
expiration, droits) et la signature. La charge est **lisible par tous** :
elle est signée, pas chiffrée. On n'y met rien de secret.

## Ce qu'il faut vérifier

```rust
    // Seul ES256 est accepté : l'algorithme ne vient jamais du jeton.
    let mut v = Validation::new(Algorithm::ES256);
    v.set_issuer(&[EMETTEUR]);
    v.set_audience(&[AUDIENCE]);
    v.leeway = 30;
```

```text
-- validation : signature, algorithme, iss, aud, exp
   jeton valide                         accepté : sub alice, scope commandes:lire
   expiré depuis une heure              refusé : ExpiredSignature
   pour une autre API (aud)             refusé : InvalidAudience
   d'un autre émetteur (iss)            refusé : InvalidIssuer
   charge modifiée : scope admin        refusé : InvalidSignature
   signé par une autre clé, même kid    refusé : InvalidSignature
   kid inconnu                          refusé : kid inconnu : cle-pirate
   alg: none, sans signature            refusé : en-tête illisible : JSON error: unknown variant `none`, expected one of `HS256`, `HS384`, `HS512`, `ES256`, `ES384`, `RS256`, `RS384`, `RS512`, `PS256`, `PS384`, `PS512`, `EdDSA` at line 1 column 13
   HS256 avec la clé publique           refusé : InvalidAlgorithm
```

Chaque ligne est une erreur réelle, vue en production :

- **l'audience** : un jeton délivré pour l'API de paiement ne doit pas
  ouvrir l'API des commandes, même s'il vient du bon fournisseur ;
- **l'expiration** : un jeton volé ne sert que quelques minutes ; la marge
  (`leeway`) absorbe les horloges un peu décalées ;
- **`alg: none`** : la norme JWT prévoit un jeton non signé, et des
  bibliothèques l'ont accepté. jsonwebtoken ne connaît même pas cet
  algorithme ;
- **la confusion d'algorithmes** : un attaquant signe en HS256 (une clé
  secrète partagée) en utilisant comme secret la clé publique, que tout le
  monde connaît. Une API qui laisserait le jeton choisir son algorithme
  vérifierait la signature avec la clé publique comme secret, et
  l'accepterait. Ici, seul ES256 est permis.

## 401 ou 403

Un extracteur axum fait la vérification une fois pour toutes les routes ;
chaque route vérifie ensuite ses **droits** :

```text
-- l'API protégée : 401 sans identité valide, 403 sans le droit
   sans jeton           401 Unauthorized jeton absent
   jeton falsifié       401 Unauthorized jeton invalide
   jeton sans le droit  403 Forbidden droit commandes:lire manquant
   jeton valide         200 OK commandes de alice
```

**401** : on ne sait pas qui vous êtes. **403** : on le sait, et vous n'avez
pas le droit. La réponse ne dit pas pourquoi le jeton est invalide : le
détail va dans les journaux, pas chez un attaquant qui cherche quelle
vérification contourner.
