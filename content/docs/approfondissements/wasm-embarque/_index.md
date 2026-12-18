---
title: "V.15 Wasm et embarqué"
bookCollapseSection: true
weight: 15
---

# Chapitre V.15 — WebAssembly et embarqué

Rust n'a besoin ni de ramasse-miettes, ni d'environnement d'exécution, ni
même de système d'exploitation. Le même langage, et souvent le même code,
peut donc aller là où peu d'autres vont : dans le navigateur et dans des
bacs à sable, compilé en **WebAssembly**, et sur des **microcontrôleurs**
de quelques centaines de kilo-octets de mémoire, sans système.

## Le fil rouge : la règle de promotion et la balance de l'entrepôt

La règle de remise par quantité doit donner le même résultat dans le
panier du navigateur et sur le serveur ; le service marketing veut en
écrire d'autres, sans pouvoir faire tomber la boutique. Et à l'entrepôt,
une balance connectée pèse les colis, sur une carte à 4 euros.

| Ce qu'on mesure | Résultat |
|---|---|
| la règle en module WebAssembly autonome | 4,6 Ko, sans import |
| la même pour le navigateur, avec wasm-bindgen | 25 Ko, et des types TypeScript générés |
| un appel dans wasmtime | 27 ns, contre 1,9 ns en natif |
| une règle qui boucle, une qui veut 1 Go, une qui panique | arrêtées toutes les trois, la boutique continue |
| le micrologiciel de la balance, deux tâches async | 4,8 Ko de flash, 508 octets de RAM |

## Plan du chapitre

1. [Un module WebAssembly](module/) : compiler pour `wasm32`, sans et
   avec la bibliothèque standard, et wasm-bindgen pour le navigateur.
2. [wasmtime, un bac à sable](wasmtime/) : exécuter du code tiers avec des
   limites de temps et de mémoire.
3. [Une balance sans système d'exploitation](embarque/) : `no_std`, une
   logique testée sur le PC, et Embassy sur un RP2040.
