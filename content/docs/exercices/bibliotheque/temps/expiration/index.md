---
title: "VI.20.1 Le panier réservé quinze minutes"
weight: 1
---

# VI.20.1 Le panier réservé quinze minutes

*Reprend le chapitre [III.3 Le temps](../../../../bibliotheque/temps/) · `Instant`, `Duration`, E0277, horloge injectée*

## L'énoncé

Les articles d'un panier sont réservés quinze minutes. La première version note l'heure d'ouverture avec `SystemTime`, puis mesure avec `Instant` :

```text
-- rustc --edition 2024 refus/vi20_expiration.rs
error[E0277]: cannot subtract `SystemTime` from `Instant`
   --> refus/vi20_expiration.rs:6:33
    |
  6 |     let ecoule = Instant::now() - ouvert_le;
    |                                 ^ no implementation for `Instant - SystemTime`
    |
    = help: the trait `Sub<SystemTime>` is not implemented for `Instant`
help: `Instant` implements trait `Sub<Rhs>`
   --> ~/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/time.rs:440:1
    |
440 | impl Sub<Duration> for Instant {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `Sub<Duration>`
...
457 | impl Sub<Instant> for Instant {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `Sub`
```

Écrire `PanierReserve::ouvrir(maintenant: Instant)` et `restant(&self, maintenant: Instant) -> Option<Duration>`, qui rend le temps restant ou `None` une fois la réservation expirée, puis `afficher(d) -> String`, « 14 min 05 s ».

## Les tests à faire passer

Ils sont dans [`src/vi20_temps/expiration.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi20_temps/expiration.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_compte_a_rebours() {
        let t0 = Instant::now();
        let panier = PanierReserve::ouvrir(t0);
        assert_eq!(
            panier.restant(t0).map(afficher).as_deref(),
            Some("15 min 00 s")
        );
        let plus_tard = t0 + Duration::from_secs(55);
        assert_eq!(
            panier.restant(plus_tard).map(afficher).as_deref(),
            Some("14 min 05 s")
        );
        assert_eq!(panier.restant(t0 + PanierReserve::DUREE), None);
        assert_eq!(panier.restant(t0 + Duration::from_secs(3600)), None);
    }

    #[test]
    fn un_instant_anterieur_ne_panique_pas() {
        let t0 = Instant::now();
        let panier = PanierReserve::ouvrir(t0 + Duration::from_secs(10));
        assert_eq!(panier.restant(t0), Some(PanierReserve::DUREE));
    }
}
```

{{% details title="Un indice" %}}
`saturating_duration_since` rend zéro au lieu de paniquer si `maintenant` précède l'ouverture ; `checked_sub` rend `None` quand la durée écoulée dépasse quinze minutes.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::time::{Duration, Instant};

/// Un panier dont les articles sont réservés pendant `DUREE`.
pub struct PanierReserve {
    debut: Instant,
}

impl PanierReserve {
    pub const DUREE: Duration = Duration::from_secs(15 * 60);

    pub fn ouvrir(maintenant: Instant) -> Self {
        PanierReserve { debut: maintenant }
    }

    /// Le temps restant, ou `None` si la réservation a expiré.
    /// `maintenant` est passé en paramètre : les tests choisissent l'heure.
    pub fn restant(&self, maintenant: Instant) -> Option<Duration> {
        Self::DUREE
            .checked_sub(maintenant.saturating_duration_since(self.debut))
            .filter(|d| !d.is_zero())
    }
}

/// « 14 min 05 s ».
pub fn afficher(d: Duration) -> String {
    format!("{} min {:02} s", d.as_secs() / 60, d.as_secs() % 60)
}
```

`SystemTime` est l'horloge murale : NTP ou un administrateur peut la reculer, et une durée calculée avec elle peut devenir négative. `Instant` ne recule jamais, mais ne dit pas l'heure : c'est l'horloge des durées, et les deux types ne se soustraient pas l'un de l'autre. Recevoir `maintenant` en paramètre plutôt qu'appeler `Instant::now()` dans la méthode permet aux tests de simuler 55 secondes ou une heure sans attendre. `saturating_duration_since` couvre un instant antérieur à l'ouverture, que le second test vérifie, au lieu de paniquer.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi20_temps::expiration::
   test vi20_temps::expiration::tests::le_compte_a_rebours ... ok
   test vi20_temps::expiration::tests::un_instant_anterieur_ne_panique_pas ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
