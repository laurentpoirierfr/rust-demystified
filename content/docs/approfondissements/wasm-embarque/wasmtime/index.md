---
title: "V.15.2 wasmtime, un bac à sable"
weight: 2
---

# V.15.2 wasmtime, un bac à sable

## Exécuter du code qu'on n'a pas écrit

Le service marketing veut écrire ses propres règles de promotion, et les
déployer sans attendre une version de la boutique. Charger une
bibliothèque dynamique écrite par d'autres dans le processus du serveur,
c'est lui donner accès à tout : mémoire, fichiers, réseau, et le pouvoir
de le faire planter. Un module WebAssembly n'a accès qu'à ce que l'hôte
lui donne. **wasmtime** l'exécute, compilé en code machine, avec des
limites ([`wasm/hote/src/main.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/wasm/hote/src/main.rs)). Sortie
du script [`demo.sh`](../module/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- module chargé et compilé en 5 ms
   importe : []
   exporte : ["memory", "remise_boucle", "remise_memoire", "remise_panique", "remise_volume"]
```

Le module **n'importe rien** : il ne peut appeler aucune fonction de
l'hôte, donc ni lire un fichier, ni ouvrir une connexion. La liste des
imports est la liste exhaustive de ses pouvoirs, vérifiable avant de
l'exécuter.

```rust
    let regle = instance.get_typed_func::<(u64, u32), u64>(&mut store, "remise_volume")?;
```

```text
-- remise_volume, appelée par la boutique
    3 × 3490 centimes : remise 0 centimes (natif : 0)
   10 × 3490 centimes : remise 3490 centimes (natif : 3490)
   60 × 3490 centimes : remise 31410 centimes (natif : 31410)
-- 1 million d'appels : 27 ns par appel en WebAssembly, 1.9 ns en natif
```

Même résultat qu'en natif. L'appel coûte 27 ns au lieu de 2 : passer la
frontière entre l'hôte et le module, et compter le carburant (ci-dessous).
Pour une règle appelée une fois par ligne de panier, c'est négligeable.

## Les limites

Chaque appel s'exécute dans un `Store`, avec deux limites : un
**carburant** (chaque instruction en consomme) et une **mémoire maximale** :

```rust
    config.consume_fuel(true);
```

```rust
        let limites = StoreLimitsBuilder::new()
            .memory_size(16 << 20)
            .trap_on_grow_failure(true)
            .build();
```

```rust
        store.set_fuel(10_000_000)?;
```

Trois règles boguées, chacune dans sa propre instance :

```text
-- les règles boguées, chacune dans sa propre instance
   remise_boucle   → arrêtée après 9 ms : wasm trap: all fuel consumed by WebAssembly
   remise_memoire  → arrêtée après 0 ms : forcing trap when growing memory to 1074855936 bytes
   remise_panique  → arrêtée après 0 ms : wasm trap: wasm `unreachable` instruction executed
-- la boutique continue : remise_volume(3490, 10) = 3490
```

- **La boucle infinie** s'arrête quand son carburant est épuisé, après
  10 millions d'instructions (9 ms). Dans un thread natif, rien ne
  l'aurait arrêtée.
- **Le gigaoctet** est refusé à la première demande de croissance de la
  mémoire : le module ne dépassera jamais 16 Mo.
- **La panique** devient une instruction `unreachable`, que wasmtime
  transforme en erreur.

Dans les trois cas, l'hôte reçoit une `Err`, et continue. C'est le même
principe que l'isolation des tâches (chapitre III.5) poussé au bout :
l'erreur d'un module ne peut pas toucher l'hôte, ni les autres modules.

## Au-delà des nombres

Ce module n'échange que des entiers. Pour des chaînes et des structures,
le **modèle de composants** de WebAssembly décrit les interfaces dans un
langage dédié (WIT), et `wasmtime::component::bindgen!` génère les types
Rust des deux côtés. **WASI** fournit aux modules des capacités
contrôlées (une horloge, un dossier précis, des sockets), accordées une
par une par l'hôte. C'est sur ces bases que des plateformes exécutent des
fonctions serverless, des filtres de proxy (Envoy) ou des extensions de
base de données.
