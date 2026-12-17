---
title: "II.16.3 Voir l'expansion"
weight: 3
---

# II.16.3 Voir l'expansion

## Ce que le compilateur compile vraiment

Une macro qui produit un code faux donne des erreurs dans un code qu'on n'a
pas écrit. Pour le lire, le compilateur sait afficher le programme après
l'expansion de toutes les macros : l'option `-Zunpretty=expanded`. Elle est
instable, réservée à la version *nightly* ; `RUSTC_BOOTSTRAP=1` la rend
accessible au compilateur stable, pour un usage ponctuel. L'outil
`cargo expand` (`cargo install cargo-expand`) fait la même chose, avec une
mise en forme et de la couleur. Sortie du script
[`demo.sh`](../declaratives/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 3. voir l'expansion
-- RUSTC_BOOTSTRAP=1 cargo rustc --bin vitrine -- -Zunpretty=expanded
   vitrine.rs : 39 lignes écrites, 93 lignes après expansion
```

## Le `derive`, développé

```text
-- impl Client, généré par #[derive(Fiche)]
impl Client {
    #[doc = r" Une fiche lisible, générée par #[derive(Fiche)]."]
    pub fn fiche(&self) -> String {
        let mut lignes =

            ::alloc::boxed::box_assume_init_into_vec_unsafe(::alloc::intrinsics::write_box_via_move(::alloc::boxed::Box::new_uninit(),
                    [::alloc::__export::must_use({
                                    ::alloc::fmt::format(format_args!("[{0}]", "Client"))
                                })]));
        lignes.push(::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("{0} : {1:?}", "nom",
                            self.nom))
                }));
…
        lignes.push(::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("{0} : ***", "carte"))
                }));
…
        lignes.join("\n")
    }
}
```

Le code produit par la macro est là, une ligne par champ, avec la carte
masquée. Et les macros qu'il utilise ont elles aussi été développées :
`vec!` est devenu une allocation de boîte convertie en vecteur, `format!`
un appel à `format_args!`. Le commentaire `///` est devenu un attribut
`#[doc]` : c'est ce qu'il a toujours été.

## Les macros déclaratives, développées

```text
-- catalogue!, compte! et plus_port!, développés
fn main() {
    let produits =
        ::alloc::boxed::box_assume_init_into_vec_unsafe(::alloc::intrinsics::write_box_via_move(::alloc::boxed::Box::new_uninit(),
                [::macros::Produit {
                            reference: "REF-1",
                            nom: "Moulin",
                            centimes: 34 * 100 + 90,
                        },
…
    {
        ::std::io::_print(format_args!("-- compte!(a b c d) = {0}\n",
                1usize + (1usize + (1usize + (1usize + 0usize)))));
    };
    let total = 10;
    {
        ::std::io::_print(format_args!("-- plus_port!(total * 2) = {0} : le total de l\'appelant ({1}), pas celui de la macro\n",
                { let total = 490; total * 2 + total }, total));
    };
```

- `catalogue!` a produit trois `Produit`, avec `$crate` remplacé par
  `::macros`, et le prix laissé en calcul (`34 * 100 + 90`), que
  l'optimiseur fera disparaître.
- `compte!` a produit sa somme imbriquée.
- `println!` est devenu `::std::io::_print(format_args!(…))`.

La dernière ligne est la plus instructive : `{ let total = 490; total * 2 +
total }`. Imprimé ainsi, le code semble calculer 1 470 ; il calcule 510. Les
deux `total` s'écrivent pareil mais ne sont pas le même identifiant : celui
de `total * 2` vient de l'appelant. L'affichage perd cette information,
que le compilateur garde. L'expansion est un outil de lecture, pas un code
à recopier.

## Ce qu'il faut retenir du chapitre

- **Une macro écrit du code pendant la compilation**, sur l'arbre
  syntaxique et non sur le texte.
- **`macro_rules!` filtre par motifs** : fragments (`literal`, `expr`,
  `ident`, `tt`…), répétitions `$( … )*`, récursion. Un appel qui ne
  correspond à aucun motif est refusé, à l'endroit exact.
- **Une macro peut écrire des tests** : 10 lignes de cas, 10 fonctions
  nommées.
- **Les macros sont hygiéniques** : `plus_port!(total * 2)` vaut 510, pas
  1 470.
- **Une macro procédurale est une crate à part**, exécutée par le
  compilateur, avec `syn` et `quote` ; elle peut rendre ses propres erreurs.
  Compiler `syn` coûte 1,8 s, une fois.
- **Voir l'expansion** : `cargo expand`, ou `-Zunpretty=expanded`. Ici,
  39 lignes deviennent 93.
