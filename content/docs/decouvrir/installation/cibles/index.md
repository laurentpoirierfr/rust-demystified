---
title: "I.4.3 Cibles et éditeur"
weight: 3
---

# I.4.3 Cibles et éditeur

## Une cible, c'est une machine et une bibliothèque C

Le service de la boutique doit tourner dans une image de conteneur minimale,
sans distribution autour : pas de `libc`, rien que le binaire. Le
[chapitre I.3](../../go-et-rust/choisir/) l'a noté : par défaut, un binaire
Rust sous Linux est lié dynamiquement à la `libc` du système. Il ne
démarrera pas dans une telle image.

Rust désigne chaque plateforme de compilation par un **triplet de cible**
(*target triple*) : processeur, fabricant, système, et bibliothèque C.

| Cible | Pour |
|---|---|
| `x86_64-unknown-linux-gnu` | Linux sur x86-64, avec la `glibc` (la cible par défaut ici) |
| `x86_64-unknown-linux-musl` | Linux sur x86-64, avec musl, liée statiquement |
| `aarch64-unknown-linux-gnu` | Linux sur ARM 64 bits (serveurs Graviton, Raspberry Pi) |
| `aarch64-apple-darwin` | macOS sur Apple Silicon |
| `x86_64-pc-windows-msvc` | Windows |
| `wasm32-unknown-unknown` | WebAssembly, pour le navigateur (chapitre V.15) |

Ajouter une cible installe sa bibliothèque standard précompilée :

```sh
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
```

## La démonstration : un binaire statique

Le script de la [page I.4.1](../rustup/demo.sh) compile le même projet pour
les deux cibles Linux, dans le conteneur Debian. Sortie :
[`resultats.txt`](resultats.txt).

```text
== 4. un binaire statique : la cible x86_64-unknown-linux-musl
target/release/boutique
  ELF 64-bit LSB pie executable, x86-64, version 1 (SYSV), dynamically linked, interpreter /lib64/ld-linux-x86-64.so.2, for GNU/Linux 3.2.0, not stripped
  taille : 434 Kio
  ldd : linux-vdso.so.1 libgcc_s.so.1 libc.so.6 /lib64/ld-linux-x86-64.so.2
  exécution : Boutique prête (x86_64, linux)
target/x86_64-unknown-linux-musl/release/boutique
  ELF 64-bit LSB pie executable, x86-64, version 1 (SYSV), static-pie linked, not stripped
  taille : 532 Kio
  ldd : statically linked
  exécution : Boutique prête (x86_64, linux)
```

Le binaire `gnu` dépend de quatre bibliothèques du système. Le binaire `musl`
n'en a aucune (`statically linked`). Il pèse 100 Kio de plus, puisqu'il
embarque sa bibliothèque C, et peut tourner dans une image vide (`FROM
scratch`).

> [!WARNING]
> musl n'est pas la glibc. Son allocateur mémoire est plus lent sous forte
> concurrence, et la résolution de noms (DNS) diffère sur quelques points. Pour
> un service qui alloue beaucoup, on remplace souvent l'allocateur (mimalloc,
> jemalloc). Ces écarts ne sont pas mesurés ici.

Compiler pour un autre processeur, ARM par exemple, demande en plus un
éditeur de liens pour cette cible. Des outils comme `cross` (qui compile dans
un conteneur) ou `cargo-zigbuild` (qui emprunte l'éditeur de liens de Zig)
s'en chargent. Le chapitre V.13 y revient.

## L'éditeur : rust-analyzer

Le compilateur Rust explique bien ses refus. Encore faut-il les voir pendant
qu'on écrit. C'est le rôle de **rust-analyzer**, le serveur de langage
(*language server*) officiel. Il fournit les erreurs au fil de la frappe, les
types déduits affichés dans le code, la complétion, les renvois vers les
définitions et les refactorisations.

| Éditeur | Comment |
|---|---|
| Visual Studio Code | l'extension « rust-analyzer » |
| RustRover (JetBrains) | son propre moteur d'analyse, intégré |
| Zed, Helix, Neovim, Emacs | rust-analyzer, par le protocole LSP |

rust-analyzer s'installe comme composant (`rustup component add
rust-analyzer`), pour être de la même version que le compilateur du projet.
L'extension de VS Code embarque aussi le sien.

## Ce qu'il faut retenir du chapitre

- **On installe Rust avec rustup, pas avec le système.** Plusieurs chaînes
  d'outils côte à côte, mises à jour toutes les six semaines, sans droits
  d'administration.
- **Le profil décide des composants.** `minimal` pour l'intégration continue
  et les conteneurs, `default` pour le poste du développeur.
- **`rust-toolchain.toml` fixe la chaîne de toute l'équipe.** rustup
  l'installe au premier appel ; dans l'intégration continue, mieux vaut
  l'installer explicitement.
- **`rust-version` annonce la version minimale d'un paquet.** Cargo refuse
  alors un compilateur trop ancien, avec un message clair.
- **Une cible musl donne un binaire statique.** Sans aucune dépendance, il
  tourne dans une image vide.
