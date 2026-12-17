---
title: "III.1.2 Formater"
weight: 2
---

# III.1.2 Formater

## La syntaxe de `format!`

`format!`, `println!`, `write!` partagent une syntaxe : `{}` pour
`Display`, `{:?}` pour `Debug`, et des options après les deux points :
remplissage, alignement, largeur, précision, signe, base. Elle est vérifiée
**à la compilation** : un argument manquant, ou un type qui n'implémente
pas `Display`, est refusé. Sortie du script
[`demo.sh`](../caracteres/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 2. formater
-- cargo run --release --bin formater
-- options de format
   [34,90 €] [     34,90 €] [34,90 €     ] [  34,90 €   ] [*****34,90 €] [+2,50 €]
   [   1.235] [-0002.50] [ff] [0b101] [1.2345e3]
   largeur en paramètre : [    Moulin] [       8]
```

| Écriture | Effet |
|---|---|
| `{:>12}`, `{:<12}`, `{:^12}` | largeur 12, aligné à droite, à gauche, centré |
| `{:*>12}` | remplissage par `*` |
| `{:+}` | signe toujours affiché |
| `{:8.3}`, `{:08.2}` | largeur 8, 3 décimales ; zéros devant |
| `{:x}`, `{:#b}`, `{:e}` | hexadécimal, binaire avec `0b`, notation scientifique |
| `{:>largeur$}`, `{:>1$}` | largeur prise dans une variable ou un argument |
| `{nom}` | une variable du contexte, sans la répéter en argument |

## `Display` et le `Formatter`

`Display` reçoit un `Formatter`, qui porte les options demandées par
l'appelant. Écrire directement avec `write!(f, …)` les ignorerait :
`{:>12}` n'alignerait rien. `f.pad` applique largeur, alignement et
remplissage au texte produit
([`src/bin/formater.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/texte/src/bin/formater.rs)) :

```rust
impl fmt::Display for Centimes {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let signe = if self.0 < 0 {
            "-"
        } else if f.sign_plus() {
            "+"
        } else {
            ""
        };
        let texte = format!("{signe}{},{:02} €", self.0.abs() / 100, self.0.abs() % 100);
        // pad respecte la largeur, l'alignement et le remplissage demandés.
        f.pad(&texte)
    }
}
```

`Debug` se dérive, et `{:#?}` l'affiche sur plusieurs lignes, indenté :

```text
   Debug : Ligne { libelle: "Moulin", quantite: 2 }
   Debug joli :
Ligne {
    libelle: "Filtre",
    quantite: 10,
}
```

## Aligner des libellés

La largeur de `{:<16}` se compte en `char`. Un libellé décomposé, un émoji
ou un caractère chinois n'occupe pas une colonne par `char` :

```text
-- {:<16} compte des char
   |Moulin          |   34,90 €|
   |Théière         |   24,50 €|
   |Café moulu     |    8,90 €|
   |Thé 🍵           |    6,90 €|
   |急須 (théière)    |   39,00 €|
```

- « Café moulu », en forme décomposée, a 11 `char` pour 10 colonnes :
  il manque une espace.
- « 🍵 » et « 急須 » occupent deux colonnes chacun dans un terminal : la
  ligne déborde.

La crate `unicode-width` donne la largeur d'affichage, selon les règles
Unicode des caractères « larges » ; il suffit de compléter soi-même :

```text
-- largeur d'affichage (unicode-width)
   |Moulin          |   34,90 €|
   |Théière         |   24,50 €|
   |Café moulu     |    8,90 €|
   |Thé 🍵          |    6,90 €|
   |急須 (théière)  |   39,00 €|
   Moulin           octets  6 · char  6 · colonnes  6
   Théière          octets  9 · char  7 · colonnes  7
   Café moulu      octets 12 · char 11 · colonnes 10
   Thé 🍵            octets  9 · char  5 · colonnes  6
   急須 (théière)     octets 18 · char 12 · colonnes 14
```

Trois mesures, trois nombres différents pour le même libellé. La largeur
d'affichage dépend aussi de la police : un navigateur ou un PDF alignent
avec un tableau, pas avec des espaces. Pour un terminal ou un fichier
texte, `unicode-width`.
