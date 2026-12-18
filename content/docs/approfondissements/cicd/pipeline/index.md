---
title: "V.13.1 Le pipeline"
weight: 1
---

# V.13.1 Le pipeline

## Les étapes

Le pipeline d'un workspace Rust enchaîne quatre vérifications, de la
moins chère à la plus chère, et refuse la fusion si l'une échoue :

1. **`cargo fmt --check`** : le code est formaté (chapitre I.6) ;
2. **`cargo clippy -- -D warnings`** : aucun avertissement du
   compilateur ni de clippy (chapitre V.1) ;
3. **`cargo test`** : les tests passent (chapitre III.8) ;
4. **`cargo deny check`** : les dépendances respectent la politique
   (page suivante).

Le fichier [`cicd/ci.yml`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/cicd/ci.yml) les écrit pour GitHub Actions.
Le livre ne l'exécute pas ; la démonstration en exécute les étapes en
local :

```yaml
      - uses: Swatinem/rust-cache@v2 # garde target/ et le registre entre deux exécutions
      - run: cargo fmt --all --check
      - run: cargo clippy --workspace --all-targets --locked -- -D warnings
      - run: cargo test --workspace --locked
```

`--locked` refuse de modifier le `Cargo.lock` : la CI compile
exactement les versions qui ont été relues, pas la dernière version
publiée la nuit précédente. Le pipeline tourne aussi **chaque nuit**, sans
modification du code : de nouvelles failles sont publiées tous les jours
(chapitre V.6).

## Le coût d'une compilation

Une machine de CI démarre vide. Sans cache, elle recompile toutes les
dépendances à chaque fois. Le service de santé n'en a que 59 (axum,
Tokio et leurs dépendances). Sortie du script [`demo.sh`](demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- cargo build -p cicd (axum et tokio, 59 crates)
   à froid, target/ vide         : 8.5 s
   à chaud, sans modification    : 0.1 s
   après modification de main.rs : 0.3 s
```

8,5 secondes sur 16 threads ; sur les deux processeurs d'une machine de
CI gratuite, plutôt une minute. Le workspace des exemples du livre compte
plus de 500 crates : sans cache, une dizaine de minutes avant le premier
test. Avec le dossier `target/` et le registre gardés d'une exécution à
l'autre, seul le code modifié est recompilé : 0,3 seconde ici. L'action
`Swatinem/rust-cache` s'en charge, avec une clé qui change quand le
`Cargo.lock` change.

Le cache a ses pièges : il grossit (plusieurs Go), et un cache restauré
d'une autre branche peut masquer un problème de compilation propre. La
plupart des équipes ajoutent une compilation complète, sans cache, chaque
nuit.

## Accélérer encore

- **Séparer les tâches** : formatage, clippy et tests en parallèle, sur
  des machines différentes ; la vérification des dépendances n'a même pas
  besoin de compiler.
- **`cargo nextest`** exécute les tests en parallèle, chaque test dans
  son processus, et nettement plus vite que `cargo test` sur un gros
  workspace.
- **Moins d'optimisation pour les tests** : le profil `dev` compile plus
  vite que `release`, mais des tests lents en `dev` (chapitre V.8)
  justifient `opt-level = 1` pour les dépendances seulement :

  ```toml
  [profile.dev.package."*"]
  opt-level = 1
  ```
