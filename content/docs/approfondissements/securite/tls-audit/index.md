---
title: "V.6.3 TLS et dépendances"
weight: 3
---

# V.6.3 TLS et dépendances

## rustls

TLS chiffre et authentifie une connexion. En Rust, la bibliothèque de
référence est **rustls** : écrite en Rust, sans les vieilles versions du
protocole (SSL, TLS 1.0 et 1.1 n'existent pas dans son code), avec un
fournisseur cryptographique interchangeable. La démonstration crée une
**autorité de certification** interne de la boutique, des certificats de
serveur signés par elle (crate `rcgen`), et des clients qui font
confiance à cette autorité ([`src/bin/tls.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/securite/src/bin/tls.rs)).
Sortie du script [`demo.sh`](../mots-de-passe/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. TLS et dépendances
-- cargo run --release --bin tls
-- client vers paiement.boutique.local, qui fait confiance à l'autorité de la boutique
   certificat valide                  connecté : TLSv1_3, TLS13_AES_256_GCM_SHA384, échange de clés Some(X25519MLKEM768), reçu "bonjour"
   client limité à TLS 1.2            connecté : TLSv1_2, TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384, échange de clés Some(secp384r1), reçu "bonjour"
   serveur TLS 1.3 seul, client 1.2   refusé : received fatal alert: ProtocolVersion
```

En TLS 1.3, l'échange de clés négocié par défaut est **X25519MLKEM768** :
un échange classique (X25519) combiné à ML-KEM, l'algorithme
**post-quantique** normalisé par le NIST en 2024. Une conversation
enregistrée aujourd'hui ne pourra pas être déchiffrée par un futur
ordinateur quantique. Ce fournisseur, `aws-lc-rs`, est celui de rustls
par défaut ; l'autre, `ring`, est marqué déprécié dans la version de
rustls utilisée ici (0.23.49), justement parce qu'il n'a pas ces
algorithmes.

## Ce que le client doit refuser

```text
   certificat expiré                  refusé : invalid peer certificate: certificate expired: verification time … (UNIX), but certificate is not valid after 1735689600 (… seconds ago)
   autre nom demandé                  refusé : invalid peer certificate: certificate not valid for name "stock.boutique.local"; certificate is only valid for DnsName("paiement.boutique.local")
   signé par une autre autorité       refusé : invalid peer certificate: BadSignature
   aucune autorité de confiance       refusé : invalid peer certificate: UnknownIssuer
```

Quatre refus, quatre attaques ou pannes : un certificat périmé, un
certificat volé à un autre service, un faux certificat fabriqué par une
autre autorité, une autorité inconnue. rustls refuse tout par défaut ; il
n'a pas d'option « ne pas vérifier le certificat » à portée de main. La
désactiver demande d'écrire son propre vérificateur, dans un module nommé
`dangerous` : ce qui se voit en revue.

## `cargo audit`

Le code de la boutique ne représente qu'une petite partie de ce qui tourne
en production : le reste, ce sont les dépendances. La base **RustSec**
recense les failles connues des crates, et `cargo audit` compare le
`Cargo.lock` avec elle :

```text
-- cargo audit, sur un projet qui épingle smallvec 1.6.0
         Loaded 1662 security advisories (from ~/.cargo/advisory-db)
       Scanning Cargo.lock for vulnerabilities (2 crate dependencies)
   Crate:     smallvec
   Version:   1.6.0
   Title:     Buffer overflow in SmallVec::insert_many
…
   Severity:  9.8 (critical)
   Solution:  Upgrade to >=0.6.14, <1.0.0 OR >=1.6.1 (patched)
```

Un débordement de tampon dans une crate écrite en Rust : elle utilisait
`unsafe` pour aller plus vite, et le garantissait mal. La sûreté de Rust
s'arrête où commence `unsafe` (chapitre II.17). Sur les exemples du livre :

```text
-- cargo audit, sur les exemples du livre
         Loaded 1662 security advisories (from ~/.cargo/advisory-db)
       Scanning Cargo.lock for vulnerabilities (524 crate dependencies)
   Crate:     chrono
   Version:   0.4.46
   Warning:   unmaintained
   Title:     chrono is unmaintained
…
-- cargo tree -i chrono
   warning: nothing to print.
```

524 crates, aucune faille connue, et un avertissement : chrono n'est plus
maintenu. Pourtant `cargo tree` ne le trouve pas : chrono est une
dépendance **optionnelle** de serde_with (amené par testcontainers), notée
dans le `Cargo.lock` mais jamais activée. `cargo audit` lit le fichier de
verrouillage, pas le graphe compilé : il signale plus que nécessaire, et
c'est le bon défaut. Le résultat dépend du jour : la base reçoit de
nouvelles failles chaque semaine. `cargo audit` s'exécute donc en CI à
chaque modification **et** chaque jour ; `cargo deny` (chapitre V.13)
ajoute les licences et les sources autorisées.

## Ce qu'il faut retenir du chapitre

- **Une empreinte de mot de passe doit être lente** : Argon2id, 46 essais
  par seconde contre 2,6 millions pour SHA-256 ; le sel rend chaque
  empreinte unique.
- **Les secrets** dans un `SecretBox` : `[REDACTED]` à l'affichage,
  `expose_secret()` visible en revue.
- **Un jeton se vérifie entièrement** : signature avec la clé du JWKS,
  algorithme imposé par l'API, émetteur, audience, expiration.
- **401 pour l'identité, 403 pour le droit**, sans dire au client ce qui a
  échoué.
- **rustls refuse par défaut** les certificats expirés, mal nommés ou
  d'une autorité inconnue, et négocie un échange de clés post-quantique.
- **`cargo audit`** en CI et chaque jour : la sûreté mémoire de Rust ne
  couvre ni les failles logiques, ni le code `unsafe` des dépendances.
