---
title: "V.13.3 Compilation croisée et images"
weight: 3
---

# V.13.3 Compilation croisée et images

## Trois cibles

Le chapitre I.4 a présenté les cibles de compilation. Les serveurs ARM
(Graviton chez AWS, Ampere chez d'autres) coûtent moins cher à
puissance égale : le service doit aussi tourner sur `aarch64`. Avec
musl, la cible embarque sa bibliothèque C, et l'éditeur de liens
`rust-lld`, livré avec Rust, suffit
([`cicd/src/main.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/cicd/src/main.rs)). Sortie du script
[`demo.sh`](../pipeline/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- --target x86_64-unknown-linux-gnu : 1.8Mo
   ELF 64-bit LSB pie executable, x86-64, version 1 (SYSV), dynamically linked, interpreter /lib64/ld-linux-x86-64.so.2, for GNU/Linux 3.2.0, not stripped
-- --target x86_64-unknown-linux-musl : 1.9Mo
   ELF 64-bit LSB pie executable, x86-64, version 1 (SYSV), static-pie linked, not stripped
-- --target aarch64-unknown-linux-musl : 2.1Mo
   ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped
```

Un binaire ARM64, compilé sur un portable x86-64, sans rien installer de
plus que la cible (`rustup target add aarch64-unknown-linux-musl`) :

```text
cargo build --release --target aarch64-unknown-linux-musl --config 'target.aarch64-unknown-linux-musl.linker="rust-lld"'
```

Cela tient parce que tout le code est en Rust. Dès qu'une crate compile du
C, il faut un compilateur C **pour la cible** :

```text
-- une crate avec du C (aws-lc-rs), pour aarch64-unknown-linux-musl
   failed to find tool "aarch64-linux-musl-gcc"
```

aws-lc-rs, le fournisseur cryptographique de rustls (chapitre V.6),
compile une bibliothèque C. Les solutions : `cargo zigbuild`, qui
emprunte le compilateur C de Zig, capable de viser n'importe quelle
cible ; `cross`, qui compile dans un conteneur muni de la bonne chaîne ;
ou une machine de CI ARM, de plus en plus courante.

## Une image vide

Le binaire musl ne dépend de rien : il peut tourner dans une image
**vide**, `FROM scratch`
([`cicd/Containerfile.scratch`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/cicd/Containerfile.scratch)) :

```dockerfile
FROM scratch
COPY cicd-musl /cicd
USER 65534
EXPOSE 8080
ENTRYPOINT ["/cicd"]
```

```text
-- images
   cicd:debian  80Mo
   cicd:scratch  1.9Mo
```

L'image Debian réduite pèse 80 Mo, dont 78 de système. L'image vide pèse
le binaire. Moins de taille, c'est un démarrage plus rapide sur un nœud
qui n'a pas encore l'image ; c'est surtout **moins de surface d'attaque** :
pas de shell, pas de gestionnaire de paquets, pas de bibliothèque à
mettre à jour, rien à signaler pour les scanners de vulnérabilités.

```text
-- /usr/bin/podman run cicd:scratch, puis curl /sante
   cicd 0.1.0, x86_64-unknown-linux-musl, release
   utilisateur : 65534
   sh dans le conteneur : crun: executable file `/bin/sh` not found: No such file or directory: OCI runtime attempted to invoke a command that was not found
```

Le service tourne sous un utilisateur sans droits (65534, `nobody`), et
un attaquant qui prendrait la main n'aurait même pas de shell. La
contrepartie : pas de shell pour déboguer non plus. On débogue avec un
conteneur éphémère attaché au même pod (`kubectl debug`), et les
certificats racines, s'il en faut, se copient dans l'image (ou sont
intégrés au binaire, comme `webpki-roots`).

Pour construire l'image en CI à partir des sources, on utilise une image
en deux étapes : une image Rust pour compiler, `scratch` pour livrer ;
`cargo-chef` y met en cache la compilation des dépendances, qui change
moins souvent que le code.

## Le processus 1

En écrivant ce chapitre, `podman stop` mettait 10 secondes à arrêter le
conteneur, puis le tuait. Le service ne gérait que Ctrl-C (SIGINT), alors
que `podman stop`, `docker stop` et Kubernetes envoient **SIGTERM**.
Hors d'un conteneur, un SIGTERM non géré tue le processus. Mais dans un
conteneur, le service est le **processus 1**, et le noyau ne lui applique
aucun comportement par défaut : le signal est ignoré, et l'orchestrateur
finit par envoyer SIGKILL, sans arrêt propre. Les requêtes en cours sont
coupées.

```rust
async fn arret() {
    let mut terme =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).unwrap();
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = terme.recv() => {}
    }
}
```

```text
-- /usr/bin/podman stop (SIGTERM) : 0.1 s
```

Le chapitre V.14 s'appuie sur ce comportement : Kubernetes arrête un pod à
chaque déploiement.

## Ce qu'il faut retenir du chapitre

- **Le pipeline** : formatage, clippy, tests et dépendances, avec
  `--locked`, à chaque modification et chaque nuit.
- **Le cache est indispensable** : 8,5 s à froid pour 59 crates, 0,3 s
  avec `target/` gardé.
- **cargo-deny** vérifie licences, failles, doublons et sources ; il a
  trouvé une licence copyleft et trois failles arrivées sans qu'on les
  choisisse.
- **Une exception s'écrit avec sa raison**, dans le dépôt.
- **La compilation croisée est gratuite pour du Rust pur** avec musl et
  `rust-lld` ; une crate en C demande zigbuild, cross ou une machine de
  la bonne architecture.
- **Un binaire statique dans une image vide** : 1,9 Mo au lieu de 80, ni
  shell ni paquets, un utilisateur sans droits.
- **Gérer SIGTERM** : processus 1 d'un conteneur, le service l'ignore
  sinon, et meurt tué au bout de 10 s.
