---
title: "V.6 Sécurité"
bookCollapseSection: true
weight: 6
---

# Chapitre V.6 — Sécurité

Rust élimine une classe entière de failles : débordements de tampon,
utilisation après libération, accès concurrents non synchronisés. C'est
beaucoup : Microsoft et l'équipe de Chrome ont chacun estimé à environ
70 % la part de ces erreurs mémoire dans leurs failles graves. Mais un service sûr en mémoire peut encore
stocker des mots de passe en clair, accepter un jeton falsifié, parler TLS
avec n'importe qui ou embarquer une dépendance vulnérable. Ce chapitre
traite ces quatre sujets, avec les crates de référence.

## Le fil rouge : les comptes clients et le paiement

La boutique stocke les mots de passe de ses clients, délègue l'identité à
un fournisseur OpenID Connect, appelle son prestataire de paiement en TLS,
et dépend de plusieurs centaines de crates.

| Ce qu'on mesure | Résultat |
|---|---|
| essais par seconde et par cœur, SHA-256 puis Argon2id | 2,6 millions, puis 46 |
| 7 jetons falsifiés ou mal adressés | 7 refusés, chacun pour sa raison |
| 7 connexions TLS, dont 5 dangereuses | 5 refusées ; échange de clés post-quantique par défaut |
| `cargo audit` sur les 524 crates des exemples | aucune faille, une crate non maintenue |

## Plan du chapitre

1. [Mots de passe et secrets](mots-de-passe/) : pourquoi une empreinte doit
   être lente, Argon2id, et des secrets qui ne s'affichent pas.
2. [Des jetons signés](jetons/) : JWT et OpenID Connect, ce qu'il faut
   vérifier, et les attaques classiques.
3. [TLS et dépendances](tls-audit/) : rustls, ce qu'un client doit refuser,
   et `cargo audit`.
