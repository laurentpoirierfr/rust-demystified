---
title: "I.3.1 Deux façons de rendre la mémoire"
weight: 1
---

# I.3.1 Deux façons de rendre la mémoire

## Le même panier, évincé

Dans le cache de la boutique, quand un nouveau panier arrive et que le cache
est plein, le plus ancien est retiré. Le code est presque le même dans les
deux langages.

En Go ([`cmd/cache/main.go`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/go-et-rust/go/cmd/cache/main.go)) :

```go
cache[client] = &panier{lignes}
ordre = append(ordre, client)
if len(cache) > capacite {
	delete(cache, ordre[tete]) // le panier n'est plus référencé
	tete++
}
```

En Rust ([`src/bin/cache.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/go-et-rust/src/bin/cache.rs)) :

```rust
cache.insert(client, Panier { lignes });
ordre.push_back(client);
if cache.len() > CAPACITE {
    let ancien = ordre.pop_front().unwrap();
    cache.remove(&ancien); // le panier est libéré ici
}
```

La différence est dans le commentaire de la ligne d'éviction.

## En Go : le ramasse-miettes passe plus tard

`delete` retire le pointeur de la table. Le panier et ses lignes restent en
mémoire : plus personne ne les désigne, mais personne ne les a rendus. C'est
le **ramasse-miettes** (*garbage collector*) qui s'en chargera, à son passage
suivant. Il parcourt alors tout ce qui est encore atteignable depuis les
variables du programme, et libère le reste.

Deux réglages décident de ce passage :

- **`GOGC`** (100 par défaut) : un nouveau passage démarre quand le tas a
  grossi de 100 % depuis le précédent. Un programme qui garde 150 Mio de
  données vivantes peut donc occuper jusqu'à 300 Mio environ avant que le
  ramasse-miettes ne passe ;
- **`GOMEMLIMIT`** (depuis Go 1.19) : une limite de mémoire. Le
  ramasse-miettes passe plus souvent à l'approche de la limite, quitte à
  consommer plus de processeur.

Ce ramasse-miettes travaille en même temps que le programme. Il ne l'arrête
que pour de très courtes pauses, et il a été beaucoup amélioré depuis 2015.
Le cas de Discord, cité au [chapitre I.2](../../projets-rust/infrastructure/),
date de 2020. La [page suivante](../mesure/) montre ce qu'il en reste
aujourd'hui.

> [!NOTE]
> Le compilateur Go fait aussi une **analyse d'échappement** (*escape
> analysis*) : une valeur qui ne sort pas de sa fonction est placée sur la
> pile, et libérée sans ramasse-miettes au retour. Seules les valeurs qui
> « s'échappent » vont sur le tas. Ici, les paniers rangés dans le cache
> s'échappent tous.

## En Rust : la libération est à la fin de la portée

`cache.remove(&ancien)` retire le panier de la table et le rend. Personne ne
le récupère : la valeur rendue sort aussitôt de portée, et le compilateur a
inséré à cet endroit l'appel à son destructeur (`Drop`). Le `Vec` des lignes
est libéré **à cette ligne précise**, de façon déterministe. Il n'y a pas de
passage plus tard, pas de marge de croissance du tas, et rien à parcourir.

C'est la règle de possession vue au [chapitre I.1](../../introduction/compilateur/) :
une valeur a un seul propriétaire, et elle est libérée quand il disparaît. Le
compilateur sait où cela arrive, puisqu'il connaît la portée de chaque
propriétaire.

## Ce que chacun coûte

| | Go | Rust |
|---|---|---|
| Qui libère | le ramasse-miettes, pendant l'exécution | le code inséré par le compilateur, en fin de portée |
| Quand | au passage suivant, selon `GOGC` et `GOMEMLIMIT` | immédiatement, à un endroit connu |
| Coût en mémoire | une marge : le tas peut grossir avant le passage | aucune marge ; l'allocateur peut garder des blocs libres |
| Coût en processeur | le parcours du tas, en parallèle du programme | une libération par valeur, au fil de l'eau |
| Coût pour le programmeur | aucun : on n'écrit rien | respecter les règles de possession et d'emprunt |

Le ramasse-miettes fait payer la machine ; la possession fait payer le
programmeur, une fois, à l'écriture. Reste à savoir combien coûte chacun, sur
un vrai programme : c'est l'objet de la [page suivante](../mesure/).
