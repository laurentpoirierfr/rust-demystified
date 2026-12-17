---
title: "III.3.1 Deux horloges"
weight: 1
---

# III.3.1 Deux horloges

## `Instant` pour mesurer, `SystemTime` pour dater

- **`Instant`** lit une horloge **monotone** : elle ne recule jamais, même
  si l'administrateur ou NTP corrige l'heure du système. Sa valeur n'a pas
  de sens seule ; seule la différence entre deux `Instant` en a un. C'est
  l'horloge de toutes les mesures de ce livre.
- **`SystemTime`** lit l'horloge **murale** : le temps écoulé depuis le
  1er janvier 1970 UTC. Elle sert à dater (un fichier, un événement), mais
  elle peut reculer : une différence entre deux `SystemTime` peut échouer.

([`src/bin/horloges.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/temps/src/bin/horloges.rs)).
Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. deux horloges
-- cargo run --release --bin horloges
-- Instant : sleep(50 ms) a duré 50 ms (≥ 50 : true)
-- SystemTime : plus de 1 700 000 000 s depuis le 1er janvier 1970 (UTC) : un nombre, pas une date
   maintenant.duration_since(dans une minute) = Err(60s)
```

`duration_since` rend un `Result` : demander le temps écoulé depuis un
moment futur est une erreur, qui porte l'écart dans l'autre sens. Avec une
horloge murale, ce « futur » peut être une date du passé que NTP vient de
corriger. En Go, `time.Now()` cache les deux horloges dans une seule
valeur ; en Java, `System.nanoTime()` et `System.currentTimeMillis()` les
séparent, comme Rust, mais sans types distincts.

Les deux types ne se mélangent pas :

```text
-- rustc --edition 2024 refus/instant_systemtime.rs
error[E0308]: mismatched types
   --> refus/instant_systemtime.rs:8:41
    |
  8 |     println!("{:?}", fin.duration_since(debut));
    |                          -------------- ^^^^^ expected `SystemTime`, found `Instant`
    |                          |
    |                          arguments to this method are incorrect
```

## `Duration` : une durée, avec son unité

`Duration` compte des secondes et des nanosecondes, sans signe. On ne
l'ajoute pas à un nombre nu : 30 quoi ?

```text
-- rustc --edition 2024 refus/instant_entier.rs
error[E0308]: mismatched types
 --> refus/instant_entier.rs:6:28
  |
6 |     let echeance = debut + 30;
  |                            ^^ expected `Duration`, found integer
```

```text
-- Duration : 1.5s = 1 s + 500000000 ns
   1.5s × 3 = 4.5s ; 1.5s - 2s = None
   Duration::from_secs_f64(0.1 + 0.2) = 300ms
```

- `Duration::from_secs(30)`, `from_millis(1500)` : l'unité est dans le nom.
- Une durée ne peut pas être négative : `checked_sub` rend `None` au lieu
  de déborder. `-` panique en cas de résultat négatif.
- `0.1 + 0.2` en flottant vaut 0,30000000000000004 ; la conversion en
  nanosecondes arrondit à 300 ms tout juste. Les durées de Rust sont
  entières : pas d'erreur cumulée en additionnant des millions de mesures.

> [!NOTE]
> Pour stocker ou transmettre un instant, on utilise un horodatage UTC
> (`jiff::Timestamp`, ou le nombre de secondes depuis 1970), jamais un
> `Instant`, qui n'a de sens que dans le processus qui l'a lu.
