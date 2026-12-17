---
title: "II.2.3 Les boucles"
weight: 3
---

# II.2.3 Les boucles

Rust a trois boucles : `loop`, `while` et `for`.

## `loop` : réessayer jusqu'à réussir

Le service de paiement répond parfois « délai dépassé ». La boutique
réessaie, trois fois au plus
([`src/bin/paiement.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/expressions/src/bin/paiement.rs)) :

```rust
fn payer_avec_essais(service: &mut ServiceDePaiement, centimes: u32) -> Option<&'static str> {
    let mut essai = 0;
    let reference = loop {
        essai += 1;
        match service.payer(centimes) {
            Ok(reference) => break reference,
            Err(erreur) if essai < 3 => println!("   essai {essai} : {erreur}, nouvel essai"),
            Err(erreur) => {
                println!("   essai {essai} : {erreur}, abandon");
                return None;
            }
        }
    };
    println!("   essai {essai} : accepté");
    Some(reference)
}
```

`loop` tourne sans fin, jusqu'à un `break` ou un `return`. `break reference`
sort de la boucle **avec une valeur** : la boucle entière est une expression,
dont la valeur initialise `reference`. Pas de variable déclarée vide avant la
boucle et remplie dedans : `reference` n'existe qu'une fois le paiement
accepté.

Le service est simulé : ses réponses sont écrites d'avance, pour une
démonstration identique à chaque exécution. Sortie du script
[`demo.sh`](../expressions/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 3. les boucles
-- cargo run --bin paiement
-- commande 1042
   essai 1 : délai dépassé, nouvel essai
   essai 2 : délai dépassé, nouvel essai
   essai 3 : accepté
   référence : Some("PAY-7731")
-- commande 1043
   essai 1 : délai dépassé, nouvel essai
   essai 2 : service indisponible, nouvel essai
   essai 3 : délai dépassé, abandon
   référence : None
```

> [!NOTE]
> Un vrai service de paiement se réessaie avec un délai croissant entre les
> essais, et une **clé d'idempotence**, pour qu'un paiement accepté dont la
> réponse s'est perdue ne soit pas débité deux fois. C'est le sujet du
> chapitre III.6 et du livre
> [Basic Knowledge](https://laurentpoirierfr.github.io/basic-knowledge/).

## `for` et les étiquettes : préparer une commande

`for` parcourt tout ce qui est **itérable** : un tableau, un vecteur, un
intervalle `1..=4`, une table. Pour préparer une commande, on cherche chaque
produit dans les entrepôts ; dès qu'on le trouve, on passe au produit
suivant
([`src/bin/entrepots.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/expressions/src/bin/entrepots.rs)) :

```rust
'produits: for produit in commande {
    for (ville, stocks) in &entrepots {
        for (nom, quantite) in stocks {
            if *nom == produit && *quantite > 0 {
                println!("   {produit:<8} : expédié depuis {ville}");
                continue 'produits;
            }
        }
    }
    println!("   {produit:<8} : introuvable, commande incomplète");
}
```

`continue` et `break` agissent sur la boucle la plus intérieure. Avec une
**étiquette** (`'produits:`), ils visent une boucle extérieure : ici,
`continue 'produits` abandonne les deux boucles intérieures et passe au
produit suivant. Sans étiquette, il faudrait une variable `trouve` et des
tests après chaque boucle.

```text
-- cargo run --bin entrepots
   Filtre   : expédié depuis Lyon
   Moulin   : expédié depuis Lille
   Théière  : introuvable, commande incomplète
   while : stock 0
   (1..=4).sum() = 10
   ligne 1 : Filtre
   ligne 2 : Moulin
   ligne 3 : Théière
```

## `while`, et les boucles à indice

`while condition { … }` tourne tant que la condition est vraie, comme
ailleurs. Il ne rend pas de valeur : rien ne garantit qu'il fasse un seul
tour, donc rien ne garantit qu'un `break valeur` soit atteint.

Rust n'a pas la boucle `for (i = 0; i < n; i++)` du C. On parcourt les
éléments eux-mêmes, et `enumerate()` donne leur numéro si besoin :

```rust
for (numero, produit) in commande.iter().enumerate() {
    println!("   ligne {} : {produit}", numero + 1);
}
```

Parcourir les éléments plutôt que les indices évite les erreurs de bornes,
et le programme n'a pas à contrôler les bornes à chaque accès `v[i]`
(chapitre II.10). C'est
aussi ce que conseillait clippy au [chapitre I.6](../../../decouvrir/outils-cargo/qualite/).

## Ce qu'il faut retenir du chapitre

- **Presque tout est expression.** Un bloc, un `if`, un `match` et une
  `loop` rendent une valeur ; la dernière expression d'un bloc, sans
  point-virgule, est sa valeur.
- **Le point-virgule transforme une expression en instruction.** Une
  fonction qui oublie de rendre sa valeur est refusée, avec la correction.
- **`match` filtre par motifs** : tuples, intervalles, liaisons, gardes. Il
  doit être exhaustif, et le compilateur signale chaque cas oublié.
- **`_` désactive l'exhaustivité.** Sur une énumération du projet, nommer
  les variantes.
- **`loop` rend une valeur avec `break`.** Une variable n'existe qu'une fois
  sa valeur connue.
- **Les étiquettes** sortent d'une boucle imbriquée sans variable drapeau, et
  **`for` parcourt les éléments**, pas les indices.
