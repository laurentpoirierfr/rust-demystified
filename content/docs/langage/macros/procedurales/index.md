---
title: "II.16.2 Une macro procédurale"
weight: 2
---

# II.16.2 Une macro procédurale : `#[derive(Fiche)]`

## Une fonction qui écrit du code

Le service client veut une fiche lisible de chaque structure : un champ par
ligne, et le numéro de carte masqué. `#[derive(Debug)]` affiche tout, carte
comprise. Une macro de dérivation sur mesure, `#[derive(Fiche)]`, produit
une méthode `fiche()`
([`src/bin/vitrine.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/macros/src/bin/vitrine.rs)) :

```rust
#[derive(Fiche)]
#[allow(dead_code)] // carte n'est jamais lue : la fiche la masque
struct Client {
    nom: String,
    ville: String,
    #[fiche(masque)]
    carte: String,
    commandes: u32,
}
```

Sortie du script [`demo.sh`](../declaratives/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. une macro procédurale : #[derive(Fiche)]
-- cargo run --release --bin vitrine
-- #[derive(Fiche)] :
[Client]
nom : "Alice"
ville : "Lyon"
carte : ***
commandes : 7
```

Une macro procédurale vit dans une crate à part, marquée
`proc-macro = true` dans son `Cargo.toml`
([`derive/`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/macros/derive/src/lib.rs)).
Le compilateur la compile d'abord, puis l'exécute pendant la compilation des
crates qui l'utilisent. Elle reçoit la définition de la structure, et rend
le code à ajouter. Deux crates font presque tout le travail :

- **`syn`** transforme les jetons reçus en arbre syntaxique : le nom du
  type, ses champs, leurs attributs ;
- **`quote`** transforme un gabarit en jetons, avec `#variable` pour
  insérer une valeur et `#(…)*` pour une répétition.

Pour chaque champ, la macro produit une ligne, masquée ou non :

```rust
            quote! { lignes.push(format!("{} : ***", #libelle)); }
        } else {
            quote! { lignes.push(format!("{} : {:?}", #libelle, self.#ident)); }
        }
    });
```

Puis elle assemble la méthode :

```rust
    quote! {
        impl #nom {
            /// Une fiche lisible, générée par #[derive(Fiche)].
            pub fn fiche(&self) -> String {
                let mut lignes = vec![format!("[{}]", #titre)];
                #(#lignes)*
                lignes.join("\n")
            }
        }
    }
    .into()
```

## Des erreurs sur mesure

La macro décide de ce qu'elle accepte. Sur une énumération, elle rend une
erreur de compilation, placée sur le nom du type, avec son propre message :

```text
-- rustc --extern boutique_derive=libboutique_derive.so refus/fiche_enum.rs
error: Fiche : seulement pour une structure, pas une énumération ni une union
 --> refus/fiche_enum.rs:5:6
  |
5 | enum Statut {
  |      ^^^^^^
```

C'est ce que font `serde`, `thiserror` (chapitre II.7) ou `clap` : une
erreur dans l'usage de la macro est signalée comme une erreur du
compilateur, au bon endroit.

## Ce qu'elle coûte

`syn` est une grosse crate : elle sait analyser toute la syntaxe de Rust. Le
script la recompile depuis zéro, avec `quote`, `proc-macro2` et la macro,
trois fois :

```text
-- compilation depuis zéro, trois fois
   syn, quote, proc-macro2 et boutique-derive : 1.82s
   syn, quote, proc-macro2 et boutique-derive : 1.81s
   syn, quote, proc-macro2 et boutique-derive : 1.82s
```

1,8 s, payées une fois par construction complète, puis gardées en cache par
Cargo. Dans un vrai projet, `syn` est presque toujours déjà là, tirée par
`serde` ou `tokio`. Le vrai coût est ailleurs : chaque `derive` ajoute du
code à compiler pour chaque type, et une macro procédurale est plus longue à
écrire et à tester qu'une fonction. La règle : une fonction si possible,
une macro déclarative si la syntaxe l'exige, une macro procédurale quand le
code dépend de la forme d'un type.
