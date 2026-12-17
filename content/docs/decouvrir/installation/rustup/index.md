---
title: "I.4.1 rustup et les chaînes d'outils"
weight: 1
---

# I.4.1 rustup et les chaînes d'outils

## Pourquoi pas le gestionnaire de paquets du système

`apt install rustc cargo` fonctionne, mais installe la version de la
distribution. Elle a souvent des mois de retard sur une version stable qui
change toutes les six semaines (voir le [chapitre I.1](../../introduction/versions/)).
Et on n'en a qu'une à la fois. Or un projet peut exiger une version précise,
un autre la version nightly, un troisième une cible de compilation de plus.

**rustup** est l'outil officiel qui règle cela. Il installe et met à jour des
**chaînes d'outils** (*toolchains*), chacune avec son compilateur `rustc`,
son Cargo et sa bibliothèque standard précompilée. Il choisit aussi, à chaque
commande, la chaîne qui convient au dossier courant.

## Installer

Sous Linux et macOS, la commande donnée par le site officiel
([rustup.rs](https://rustup.rs)) :

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Sous Windows, on télécharge `rustup-init.exe` sur le même site. Il faut aussi
un éditeur de liens : les outils de compilation C++ de Visual Studio sous
Windows, les outils en ligne de commande de Xcode sous macOS, `gcc` ou `clang`
sous Linux. Rust compile lui-même son code, mais délègue l'assemblage final
de l'exécutable à l'éditeur de liens du système.

Tout s'installe dans le dossier de l'utilisateur, sans droits
d'administration : les chaînes dans `~/.rustup`, les commandes dans
`~/.cargo/bin`. `cargo`, `rustc` et les autres y sont de petits relais qui
passent la main à la bonne chaîne.

> [!WARNING]
> Lire un script avant de le passer à `sh` est une bonne habitude. Ici, le
> script vient du projet Rust, par HTTPS. La démonstration ci-dessous
> télécharge plutôt `rustup-init`, le binaire d'installation, dans une
> version figée.

## La démonstration

Le script [`demo.sh`](demo.sh) installe Rust dans un conteneur Debian vierge,
supprimé à la fin. Les versions sont figées : rustup 1.29.3, Rust 1.100.1.
Sortie : [`resultats.txt`](resultats.txt).

```text
== 1. installation : rustup-init --profile minimal --default-toolchain 1.100.1
durée (réseau compris) : 12 s
rustup 1.29.3 (edbc831ce 2026-11-02)
rustc 1.100.1 (20ddd0171 2026-11-25)
cargo 1.100.1 (3acc79c0c 2026-11-05)
composants installés :
  cargo-x86_64-unknown-linux-gnu
  rust-std-x86_64-unknown-linux-gnu
  rustc-x86_64-unknown-linux-gnu
place occupée : ~/.rustup 600M, ~/.cargo 21M
```

Douze secondes, réseau compris : la durée dépend surtout du débit de la
connexion. La place, elle, surprend : 600 Mio pour le profil
minimal. C'est le compilateur et LLVM, sur lequel il s'appuie, plus la
bibliothèque standard précompilée pour la cible.

## Profils et composants

Une chaîne d'outils est faite de **composants**. Le **profil** choisi à
l'installation décide desquels :

| Profil | Composants | Pour qui |
|---|---|---|
| `minimal` | `rustc`, `cargo`, `rust-std` | intégration continue, conteneurs |
| `default` | + `rustfmt`, `clippy`, `rust-docs` | le poste du développeur |
| `complete` | tous les composants disponibles | rarement utile |

On ajoute un composant à tout moment :

```sh
rustup component add rustfmt clippy      # formateur et analyseur
rustup component add rust-analyzer       # serveur de langage, pour l'éditeur
rustup component add rust-src            # sources de std, pour l'éditeur
```

## Canaux, versions et mises à jour

Une chaîne d'outils se nomme par son canal ou sa version :

| Nom | Ce que c'est |
|---|---|
| `stable` | la dernière version stable, qui avance toutes les six semaines |
| `beta`, `nightly` | la prochaine version, et la construction de la nuit |
| `1.85.0` | une version précise, qui ne bouge plus |
| `nightly-2026-12-01` | une construction de nuit précise |

```sh
rustup update                    # met à jour stable (et les autres canaux suivis)
rustup toolchain install 1.85.0  # ajoute une version précise
rustup default stable            # la chaîne utilisée hors de tout projet
cargo +nightly build             # une commande avec une autre chaîne
```

Le `+nightly` est propre aux relais de rustup. Il sert surtout pour un essai
ponctuel. Pour un projet, la version se fixe dans un fichier : c'est la
[page suivante](../version/).
