---
title: "III.8.3 Une vraie base, et un banc d'essai"
weight: 3
---

# III.8.3 Une vraie base, et un banc d'essai

## Le dernier moulin, sur PostgreSQL

Certains défauts n'existent qu'avec une vraie base : une requête SQL
fausse, une contrainte oubliée, une course entre deux transactions. Une
base simulée en mémoire ne les montre pas. **testcontainers** lance un vrai
PostgreSQL dans un conteneur pour la durée d'un test, sur un port libre, et
le détruit à la fin, quand la valeur qui le représente est abandonnée
([`tests/stock_postgres.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/tests-boutique/tests/stock_postgres.rs)) :

```rust
    let conteneur = Postgres::default()
        .with_name("docker.io/library/postgres")
        .with_tag("18-alpine")
        .start()
        .await
        .unwrap();
    let port = conteneur.get_host_port_ipv4(5432).await.unwrap();
```

Le nom complet de l'image est nécessaire avec Podman, qui refuse les noms
courts. Deux tests, sur un stock d'un seul moulin :

- **lire puis écrire** : deux commandes lisent le stock (1), puis écrivent
  chacune `stock - 1` ;
- **une mise à jour conditionnelle** : vingt commandes simultanées, sur
  vingt connexions, exécutent
  `update produit set stock = stock - 1 where id = 1 and stock >= 1`.

Sortie du script [`demo.sh`](../unitaires/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. une vraie base, et un banc d'essai
-- cargo test --test stock_postgres -- --ignored --nocapture --test-threads=1
running 2 tests
test lire_puis_ecrire_survend ...    PostgreSQL 18 prêt en 2.3 s
   lire puis écrire : 2 commandes acceptées, stock final 0
ok
test update_conditionnel_vend_une_fois ...    PostgreSQL 18 prêt en 2.1 s
   update conditionnel, 20 commandes simultanées : 1 acceptée, stock final 0
ok
```

Deux commandes pour un moulin : la mise à jour perdue, que le chapitre sur
les transactions de [Basic Knowledge](https://laurentpoirierfr.github.io/basic-knowledge/) explique en détail. La mise à jour
conditionnelle laisse PostgreSQL arbitrer : une seule des vingt commandes
trouve un stock positif. Le premier test **documente** le défaut (il
vérifie que deux commandes passent) ; le second protège la bonne version.

Chaque test démarre son conteneur : un peu plus de 2 s, à chaque fois. Ces
tests sont marqués `#[ignore = "nécessite Docker ou Podman"]` : `cargo test`
reste rapide et sans dépendance, et la CI les lance avec `--ignored`. Pour
une grande suite, on partage un conteneur entre les tests, chacun dans sa
propre base ou sa propre transaction annulée à la fin.

## Un banc d'essai

La version vérifiée du total ajoute des tests de débordement à chaque ligne.
Combien coûtent-ils ? `cargo bench` lance les bancs d'essai du dossier
`benches/` ; **criterion** répète chaque mesure, estime un intervalle de
confiance, et signale les mesures aberrantes
([`benches/total.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/tests-boutique/benches/total.rs)) :

```rust
        c.bench_function(&format!("naif/{n}"), |b| {
            b.iter(|| total_naif(black_box(&panier), black_box(10)))
        });
        c.bench_function(&format!("verifie/{n}"), |b| {
            b.iter(|| total(black_box(&panier), black_box(10)))
        });
```

`black_box` empêche le compilateur de calculer le résultat une fois pour
toutes, à la compilation.

```text
-- cargo bench --bench total
naif/10                 time:   [5.4513 ns 5.4788 ns 5.5216 ns]
…
verifie/10              time:   [15.534 ns 15.569 ns 15.606 ns]
…
naif/1000               time:   [263.75 ns 264.23 ns 264.72 ns]
…
verifie/1000            time:   [1.1098 µs 1.2095 µs 1.3069 µs]
Found 11 outliers among 100 measurements (11.00%)
```

Les trois nombres sont la borne basse, l'estimation et la borne haute.

- La version vérifiée est **3 à 4,5 fois plus lente**. Ce ne sont pas les
  tests eux-mêmes, qui coûtent un cycle : la version naïve est **vectorisée**
  par le compilateur (plusieurs lignes par instruction SIMD),
  alors que la version vérifiée peut s'arrêter à chaque ligne, ce qui
  l'empêche.
- Mais 15 ns pour un panier de 10 lignes, c'est deux mille fois moins qu'une
  requête HTTP sur la boucle locale (III.6.3). Le défaut de la version naïve,
  lui, coûtait une commande facturée cinquante fois moins.
- La mesure sur 1 000 lignes est bruitée (11 % de mesures aberrantes, un
  intervalle large) : d'autres programmes tournaient sur la machine. criterion
  le signale au lieu de le cacher ; on relance avant de conclure.

## Ce qu'il faut retenir du chapitre

- **Les tests sont dans le langage** : `#[test]`, `cargo test`, en
  parallèle ; des tests unitaires dans un module `#[cfg(test)]`, des tests
  d'API publique dans `tests/`.
- **Des tables de cas**, chaque seuil testé des deux côtés, chaque cas
  nommé.
- **Les exemples de la documentation sont exécutés** : elle ne peut pas
  mentir longtemps.
- **Les propriétés trouvent ce qu'on n'a pas imaginé** : contre un oracle,
  réduites au cas minimal. Mais 256 tirages uniformes n'ont rien trouvé : il
  faut y ajouter les valeurs extrêmes.
- **En release, l'arithmétique déborde sans rien dire** : une facture
  cinquante fois trop basse. `checked_*`, ou un type plus large.
- **Une vraie base pour ce qui en dépend** : testcontainers, 2 s par
  conteneur, et la mise à jour perdue prouvée sur PostgreSQL 18.
- **criterion mesure avant de conclure** : la sûreté coûte ici 10 ns, et le
  bruit se voit.
