---
title: "V.15.3 Une balance sans système d'exploitation"
weight: 3
---

# V.15.3 Une balance sans système d'exploitation

## `no_std`

Un microcontrôleur comme le RP2040 (le processeur du Raspberry Pi Pico,
quelques euros) a 264 Ko de RAM, 2 Mo de flash, pas de système
d'exploitation, et pas d'allocateur. Rust s'y compile en `no_std` : sans
la bibliothèque standard (fichiers, threads, `Vec`), mais avec `core`
(types, traits, itérateurs, `Option`, `Result`) intact. La crate
`heapless` fournit des collections à capacité fixe, réservées à la
compilation.

La logique de la balance est une crate `no_std` ordinaire : lisser les
mesures du capteur, tarer, convertir en grammes, n'annoncer un poids que
s'il est stable ([`embarque/balance/src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/embarque/balance/src/lib.rs)) :

```rust
    pub fn poids_stable(&self, tolerance: u16) -> Option<u32> {
        let moyenne = self.moyenne()?;
```

Parce qu'elle ne dépend d'aucun matériel, elle se **teste sur le PC**,
avec `cargo test`, comme n'importe quelle crate. Sortie du script
[`demo.sh`](../module/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test -p balance (sur le PC)
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
```

C'est la même séparation que l'architecture hexagonale du chapitre V.5 :
le domaine (la balance) ne connaît pas l'adaptateur (le convertisseur
analogique du RP2040).

## Embassy : async sur un microcontrôleur

Un micrologiciel fait plusieurs choses à la fois : lire un capteur toutes
les 20 ms, piloter un affichage, répondre à un bouton. Sans système, on
écrit d'habitude une boucle et des interruptions. **Embassy** apporte
`async`/`await` : chaque activité est une tâche, l'exécuteur les fait
avancer à tour de rôle, et met le processeur en veille quand aucune n'a
rien à faire ([`embarque/firmware/src/main.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/embarque/firmware/src/main.rs)) :

```rust
#[embassy_executor::task]
async fn mesurer(mut adc: Adc<'static, Async>, mut capteur: Channel<'static>) {
    let mut balance: Balance<16> = Balance::new(2000);
```

```rust
        if let Some(grammes) = balance.poids_stable(8) {
            POIDS.signal(grammes);
        }
        Timer::after_millis(20).await;
```

```rust
#[embassy_executor::task]
async fn afficher(mut led: Output<'static>) {
    loop {
        let grammes = POIDS.wait().await;
        led.set_level(if grammes > 0 { Level::High } else { Level::Low });
    }
}
```

`adc.read(...).await` attend l'interruption de fin de conversion du
convertisseur, sans boucle d'attente active ; `Timer::after_millis`
programme le minuteur matériel. Les deux tâches communiquent par un
`Signal`, sans allocation. Ce sont les mêmes `Future` que Tokio
(chapitre III.5), avec un autre exécuteur.

```text
-- cargo build --release (micrologiciel, cible thumbv6m-none-eabi)
   ELF 32-bit LSB executable, ARM, EABI5 version 1 (GNU/Linux), statically linked, not stripped
   .vector_table      192   268435712
   .text             4324   268435904
   .rodata             16   268440228
   .data                0   536870912
   .bss               508   536870912
   .boot2             256   268435456
```

4,8 Ko de flash (table des vecteurs, code, chargeur d'amorçage du
RP2040) et **508 octets de RAM**, tâches comprises : l'état de chaque
`async fn` est une structure de taille connue à la compilation,
réservée statiquement. Pas de tas, pas de pile par tâche.

La démonstration s'arrête à la compilation : sans carte branchée, rien à
exécuter. Sur une vraie carte, `probe-rs run` flashe le binaire par la
sonde de débogage et affiche les journaux du micrologiciel.

## Ce qu'il faut retenir du chapitre

- **WebAssembly est une cible de plus** : `wasm32-unknown-unknown`, 4,6
  Ko pour un module `no_std`.
- **wasm-bindgen** relie Rust et JavaScript : chaînes converties, types
  TypeScript générés ; le panier calcule avec le code du serveur.
- **wasmtime exécute du code tiers en bac à sable** : aucun import, donc
  aucun pouvoir ; carburant et mémoire limités ; une erreur du module est
  une `Err` pour l'hôte.
- **Le prix** : 27 ns par appel au lieu de 2, négligeable pour une règle
  métier.
- **`no_std`** garde `core` et le système de types ; la logique se teste
  sur le PC.
- **Embassy** apporte async aux microcontrôleurs : deux tâches en 4,8 Ko de
  flash et 508 octets de RAM.
