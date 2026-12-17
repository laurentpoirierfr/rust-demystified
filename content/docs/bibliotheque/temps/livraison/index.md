---
title: "III.3.2 La date de livraison"
weight: 2
---

# III.3.2 La date de livraison

## Des dates civiles

`jiff` distingue soigneusement :

| Type | Ce qu'il représente | Exemple |
|---|---|---|
| `civil::Date` | un jour du calendrier, sans heure ni fuseau | 2026-05-12 |
| `civil::DateTime` | un jour et une heure, sans fuseau | 2026-05-12 09:15 |
| `Timestamp` | un instant précis, en UTC | 2026-05-12T07:15:00Z |
| `Zoned` | un instant, dans un fuseau | 2026-05-12T09:15+02:00[Europe/Paris] |

Un jour férié est une `Date` : le 14 juillet est férié toute la journée, à
Paris, quelle que soit l'heure. Une commande est un `Zoned` : elle a eu
lieu à un instant précis, que l'on convertit à l'heure de l'entrepôt.

## Jours ouvrés et heure limite

([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/temps/src/lib.rs))

```rust
pub fn ouvre(jour: Date) -> bool {
    !matches!(jour.weekday(), Weekday::Saturday | Weekday::Sunday) && !FERIES.contains(&jour)
}
```

```rust
pub fn livraison(commande: &Zoned, delai: u32) -> Date {
    let locale = commande.in_tz("Europe/Paris").unwrap();
    let jour = locale.date();
    let mut expedition = if ouvre(jour) && locale.time() < HEURE_LIMITE {
        jour
    } else {
        jour_ouvre_suivant(jour)
    };
    for _ in 0..delai {
        expedition = jour_ouvre_suivant(expedition);
    }
    expedition
}
```

La règle tient en trois lignes : convertir à l'heure de Paris, choisir le
jour d'expédition selon l'heure limite, avancer de `delai` jours ouvrés.
Sortie du script [`demo.sh`](../horloges/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. la date de livraison
-- cargo run --release --bin livraison
-- livraison en 2 jours ouvrés, départ avant 14 h (heure de Paris)
   mardi matin            mar. 12/05 09:15 (Paris) → ven. 15/05 : J+3
   mardi 14 h 05          mar. 12/05 14:05 (Paris) → lun. 18/05 : J+6
   vendredi soir          ven. 15/05 18:30 (Paris) → mer. 20/05 : J+5
   veille de l'Ascension  mer. 13/05 16:00 (Paris) → mar. 19/05 : J+6
   samedi                 sam. 16/05 10:00 (Paris) → mer. 20/05 : J+4
   Montréal, mardi 9 h    mar. 12/05 15:00 (Paris) → lun. 18/05 : J+6
   Tokyo, mardi 18 h      mar. 12/05 11:00 (Paris) → ven. 15/05 : J+3
-- jours ouvrés en mai 2026 : 17 sur 31
```

- « 2 jours ouvrés » ne fait jamais J+2 cette semaine-là : l'Ascension,
  jeudi 14 mai, décale tout. Cinq minutes de retard le mardi coûtent trois
  jours.
- Le client de Montréal commande à 9 h chez lui : il est 15 h à Paris,
  l'heure limite est passée. Celui de Tokyo commande à 18 h chez lui : il
  est 11 h à Paris, la commande part le jour même.
- Mai 2026 n'a que 17 jours ouvrés : quatre fériés en semaine.

La liste des fériés est écrite à la main pour deux ans : Pâques et
l'Ascension changent chaque année. Une crate comme `holidays` ou un
référentiel de l'entreprise s'en charge en production. La date affichée
(« mar. 12/05 ») est formatée à la main : `strftime` de `jiff` donne les
noms anglais, et la traduction relève d'une bibliothèque de localisation.
