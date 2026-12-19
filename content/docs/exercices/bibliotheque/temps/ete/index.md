---
title: "VI.20.3 La nuit du changement d'heure"
weight: 3
---

# VI.20.3 La nuit du changement d'heure

*Reprend le chapitre [III.3 Le temps](../../../../bibliotheque/temps/) · `Zoned`, heure inexistante, `1.day()` et `24.hours()`*

## L'énoncé

Le rappel quotidien des paniers abandonnés part à 2 h 30, heure de Paris. Écrire `rappel(jour) -> Zoned`, `heures_dans_la_journee(jour) -> i64`, et `demain_et_24_heures(depuis) -> (Zoned, Zoned)`, puis vérifier ce qui se passe la nuit du 29 mars 2026.

## Les tests à faire passer

Ils sont dans [`src/vi20_temps/ete.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi20_temps/ete.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn l_heure_qui_n_existe_pas() {
        assert_eq!(
            rappel(date(2026, 3, 28)).strftime("%H:%M %Z").to_string(),
            "02:30 CET"
        );
        // Dans la nuit du 29 mars 2026, Paris passe de 2 h à 3 h : 2 h 30 n'existe pas.
        assert_eq!(
            rappel(date(2026, 3, 29)).strftime("%H:%M %Z").to_string(),
            "03:30 CEST"
        );
    }

    #[test]
    fn des_jours_de_23_et_25_heures() {
        assert_eq!(heures_dans_la_journee(date(2026, 3, 28)), 24);
        assert_eq!(heures_dans_la_journee(date(2026, 3, 29)), 23);
        assert_eq!(heures_dans_la_journee(date(2026, 10, 25)), 25);
    }

    #[test]
    fn demain_n_est_pas_toujours_dans_24_heures() {
        let samedi: Zoned = "2026-03-28T18:00[Europe/Paris]".parse().unwrap();
        let (demain, dans_24h) = demain_et_24_heures(&samedi);
        assert_eq!(demain.strftime("%a %H:%M").to_string(), "Sun 18:00");
        assert_eq!(dans_24h.strftime("%a %H:%M").to_string(), "Sun 19:00");
    }
}
```

{{% details title="Un indice" %}}
`to_datetime(…).in_tz("Europe/Paris")` applique la stratégie « compatible » : une heure qui n'existe pas est avancée de la durée du saut. `duration_until` donne la durée réelle entre deux instants.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use jiff::civil::{Date, time};
use jiff::{ToSpan, Zoned};

const PARIS: &str = "Europe/Paris";

/// L'heure d'envoi du rappel quotidien de 2 h 30, à Paris, le jour donné.
/// Une heure qui n'existe pas est décalée d'autant (stratégie « compatible »).
pub fn rappel(jour: Date) -> Zoned {
    jour.to_datetime(time(2, 30, 0, 0))
        .in_tz(PARIS)
        .expect("fuseau connu")
}

/// La durée réelle d'une journée à Paris, en heures.
pub fn heures_dans_la_journee(jour: Date) -> i64 {
    let debut = jour
        .to_zoned(jiff::tz::TimeZone::get(PARIS).expect("fuseau connu"))
        .expect("date valide");
    let fin = debut.tomorrow().expect("date valide");
    debut.duration_until(&fin).as_hours()
}

/// « Demain à la même heure » et « dans 24 heures » ne disent pas la même chose.
pub fn demain_et_24_heures(depuis: &Zoned) -> (Zoned, Zoned) {
    (
        depuis.checked_add(1.day()).expect("date valide"),
        depuis.checked_add(24.hours()).expect("date valide"),
    )
}
```

Le 29 mars 2026, les horloges de Paris passent de 2 h à 3 h : 2 h 30 n'existe pas, et jiff le place à 3 h 30 heure d'été. Une tâche planifiée « à 2 h 30 » ne s'exécute donc pas à 2 h 30 cette nuit-là ; à l'automne, une heure entre 2 h et 3 h existera deux fois. La journée elle-même dure 23 heures, et celle du 25 octobre, 25. Enfin, `1.day()` ajoute un jour civil, et `24.hours()` une durée exacte : depuis le samedi 18 h, le premier donne dimanche 18 h, le second dimanche 19 h. Le choix dépend de ce que l'utilisateur attend, à dire dans la spécification.

Sortie du script [`demo.sh`](../expiration/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi20_temps::ete::
   test vi20_temps::ete::tests::demain_n_est_pas_toujours_dans_24_heures ... ok
   test vi20_temps::ete::tests::des_jours_de_23_et_25_heures ... ok
   test vi20_temps::ete::tests::l_heure_qui_n_existe_pas ... ok
   test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Une durée se mesure sur `Instant`, l'horloge monotone ; une date s'affiche avec `SystemTime` ou jiff. Le compilateur refuse de les mélanger (E0277), et passer « maintenant » en paramètre rend le code testable.
- Un délai en jours se calcule sur des dates civiles, sans heure ni fuseau : jiff connaît la longueur des mois et des années.
- Dans un fuseau, une journée peut durer 23 ou 25 heures et une heure peut ne pas exister : « demain à la même heure » (`1.day()`) et « dans 24 heures » (`24.hours()`) sont deux calculs différents.
