---
title: "VI.20.2 Le délai de rétractation"
weight: 2
---

# VI.20.2 Le délai de rétractation

*Reprend le chapitre [III.3 Le temps](../../../../bibliotheque/temps/) · `civil::Date`, `ToSpan`, jours ouvrés*

## L'énoncé

Le client peut se rétracter pendant quatorze jours après la livraison ; si le dernier jour tombe un samedi, un dimanche ou un jour férié, il est reporté au jour ouvré suivant. Écrire `dernier_jour(livraison: Date) -> Date` et `jours_restants(livraison, aujourd_hui) -> Option<i32>`.

## Les tests à faire passer

Ils sont dans [`src/vi20_temps/retractation.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi20_temps/retractation.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_au_jour_ouvre() {
        // Livré le jeudi 16 avril : le 30 avril est un jeudi ouvré.
        assert_eq!(dernier_jour(date(2026, 4, 16)), date(2026, 4, 30));
        // Livré le vendredi 17 avril : le 1er mai est férié, puis viennent
        // samedi et dimanche ; report au lundi 4 mai.
        assert_eq!(dernier_jour(date(2026, 4, 17)), date(2026, 5, 4));
    }

    #[test]
    fn le_compte_des_jours() {
        assert_eq!(
            jours_restants(date(2026, 4, 17), date(2026, 4, 20)),
            Some(14)
        );
        assert_eq!(jours_restants(date(2026, 4, 17), date(2026, 5, 4)), Some(0));
        assert_eq!(jours_restants(date(2026, 4, 17), date(2026, 5, 5)), None);
        // Fin février d'une année non bissextile : jiff compte les jours réels.
        assert_eq!(dernier_jour(date(2027, 2, 20)), date(2027, 3, 8));
    }
}
```

{{% details title="Un indice" %}}
`livraison.checked_add(14.days())` ajoute des jours civils. La soustraction de deux `Date` donne un `Span`, dont `get_days()` lit le nombre de jours.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use jiff::ToSpan;
use jiff::civil::{Date, Weekday, date};

/// Les jours fériés de 2026 qui servent aux tests.
const FERIES: [Date; 3] = [date(2026, 5, 1), date(2026, 5, 8), date(2026, 5, 14)];

fn ouvre(jour: Date) -> bool {
    !matches!(jour.weekday(), Weekday::Saturday | Weekday::Sunday) && !FERIES.contains(&jour)
}

/// Le dernier jour pour se rétracter : quatorze jours après la livraison,
/// reporté au jour ouvré suivant s'il tombe un samedi, un dimanche ou un férié.
pub fn dernier_jour(livraison: Date) -> Date {
    let mut fin = livraison
        .checked_add(14.days())
        .expect("date dans les limites");
    while !ouvre(fin) {
        fin = fin.tomorrow().expect("date dans les limites");
    }
    fin
}

/// Les jours restants pour se rétracter, ou `None` si le délai est passé.
pub fn jours_restants(livraison: Date, aujourd_hui: Date) -> Option<i32> {
    let restant = (dernier_jour(livraison) - aujourd_hui).get_days();
    (restant >= 0).then_some(restant)
}
```

Le délai se compte en jours civils : une `Date` jiff n'a ni heure ni fuseau, et un changement d'heure ne peut pas décaler le résultat d'un jour. Le 17 avril 2026 plus quatorze jours donne le 1er mai, férié, suivi d'un week-end : le délai court jusqu'au lundi 4 mai. jiff connaît la longueur des mois : le 20 février 2027 plus quatorze jours donne le 6 mars, un samedi, reporté au lundi 8. La liste des jours fériés est une donnée, ici réduite à ceux des tests ; le chapitre III.3 en donne une plus complète.

Sortie du script [`demo.sh`](../expiration/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi20_temps::retractation::
   test vi20_temps::retractation::tests::le_compte_des_jours ... ok
   test vi20_temps::retractation::tests::report_au_jour_ouvre ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
