---
title: "V.13.2 La politique des dépendances"
weight: 2
---

# V.13.2 La politique des dépendances

## cargo-deny

`cargo audit` (chapitre V.6) cherche les failles connues. **cargo-deny**
va plus loin, avec quatre vérifications, réglées dans un fichier
`deny.toml` :

- **advisories** : les failles connues et les crates abandonnées ;
- **licenses** : chaque dépendance a une licence de la liste autorisée ;
- **bans** : des crates interdites, des dépendances sans version, et les
  crates présentes en plusieurs versions ;
- **sources** : les crates viennent de crates.io, pas d'un dépôt git ou
  d'un registre inconnu.

## Une première politique

Une politique écrite sans regarder les dépendances : des licences
permissives, aucune faille, aucune dépendance sans version
([`cicd/deny-premier.toml`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/cicd/deny-premier.toml)). Sur le
workspace des exemples du livre, sortie du script
[`demo.sh`](../pipeline/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo deny check, première politique (cicd/deny-premier.toml)
   (code de sortie : 7)
   rejected : inferno 0.11.21, failed to satisfy license requirements
   vulnerability : curve25519-dalek 4.1.3, Scalar Multiplication Arithmetic Bug in AVX-512 Backend
   vulnerability : quick-xml 0.26.0, Quadratic run time when checking a start tag for duplicate attribute names
   vulnerability : quick-xml 0.26.0, Unbounded namespace-declaration allocation in `NsReader` enables memory-exhaustion denial of service
   wildcard : hexa-service 0.1.0, found 1 wildcard dependency for crate 'hexa-service'
   wildcard : introduction 0.1.0, found 1 wildcard dependency for crate 'introduction'
   wildcard : macros 0.1.0, found 1 wildcard dependency for crate 'macros'
   avertissements 34 duplicate
   advisories ÉCHEC, bans ÉCHEC, licenses ÉCHEC, sources ok
```

Sept erreurs, et aucune n'était connue en écrivant les chapitres :

- **`inferno`**, la crate qui dessine les graphes de flammes de pprof
  (chapitre V.8), est sous **CDDL-1.0**, une licence copyleft. Personne ne
  l'a choisie : elle est arrivée avec pprof ;
- **trois failles**, dans `quick-xml` (encore via pprof) et dans
  `curve25519-dalek` (via le client NATS du chapitre V.12). Au chapitre
  V.6, `cargo audit` ne trouvait rien : ces crates sont arrivées depuis ;
- **trois dépendances par chemin sans version** (`path = "../domaine"`),
  qu'une crate publiée ne pourrait pas avoir.

## Décider, et écrire pourquoi

Chaque erreur se règle de l'une de trois façons : mettre à jour la
dépendance, la retirer, ou **l'accepter en écrivant pourquoi**. Ici, pas
de version corrigée de `quick-xml` compatible avec pprof ; les failles
concernent l'analyse d'un XML hostile, et inferno ne lit que le XML qu'il
produit. La faille de `curve25519-dalek` ne touche que son code AVX-512,
qui n'est pas activé dans la version 4.1
([`deny.toml`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/deny.toml)) :

```toml
ignore = [
    { id = "RUSTSEC-2026-0194", reason = "quick-xml, via le graphe de flammes de pprof (V.8) : n'analyse que notre propre XML" },
    { id = "RUSTSEC-2026-0195", reason = "quick-xml, même raison" },
    { id = "RUSTSEC-2026-0620", reason = "curve25519-dalek 4.1 : le backend AVX-512 n'y est pas activé" },
]
```

```toml
exceptions = [
    # Copyleft, mais seulement dans l'outil de profilage du chapitre V.8, jamais livré.
    { crate = "inferno", allow = ["CDDL-1.0"] },
]
```

```text
-- cargo deny check, politique définitive (deny.toml)
   (code de sortie : 0)
   avertissements 34 duplicate
   advisories ok, bans ok, licenses ok, sources ok
```

L'exception est **dans le dépôt**, relue comme du code, avec sa raison.
Une exception sans raison, ou dont la raison n'est plus vraie (le jour où
le profileur entre dans un service livré), se repère en revue. cargo-deny
signale aussi les exceptions devenues inutiles : une faille ignorée qui
n'est plus présente, une licence autorisée que plus personne n'utilise.

## Les doublons

```text
-- quelques doublons
   base64 : 0.22.1, 0.23.1
   rand : 0.8.8, 0.9.5, 0.10.5
   reqwest : 0.12.28, 0.13.5
   syn : 2.0.119, 3.0.10
   tungstenite : 0.29.0, 0.30.0
```

34 crates sont compilées en plusieurs versions, parce que deux
dépendances en demandent des versions incompatibles. Ce n'est pas une
erreur (Cargo sait faire), mais chaque doublon coûte du temps de
compilation et de la taille de binaire, et deux types `Request` de
`reqwest` différents ne sont pas interchangeables. Certains sont de mon
fait : le chapitre V.11 a pris `tokio-tungstenite` 0.30, alors qu'axum
utilise `tungstenite` 0.29. La politique les signale sans les refuser ;
on les réduit à chaque mise à jour.
