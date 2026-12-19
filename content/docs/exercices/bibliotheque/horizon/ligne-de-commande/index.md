---
title: "VI.26.1 L'outil d'import des tarifs"
weight: 1
---

# VI.26.1 L'outil d'import des tarifs

*Reprend le chapitre [III.9 Tour d'horizon](../../../../bibliotheque/horizon/) · clap `derive`, `ValueEnum`, `try_parse_from`*

## L'énoncé

Écrire la structure `Options` de l'outil `import-tarifs` : un fichier obligatoire, un format CSV ou JSON (CSV par défaut), une marge en pourcentage de 0 à 200 (30 par défaut) et un drapeau `--essai`. Tester les valeurs par défaut, les options, et la nature de chaque refus.

## Les tests à faire passer

Ils sont dans [`src/vi26_horizon/ligne_de_commande.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi26_horizon/ligne_de_commande.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;

    #[test]
    fn valeurs_par_defaut() {
        let o = Options::try_parse_from(["import-tarifs", "tarifs.csv"]).unwrap();
        assert_eq!((o.format, o.marge, o.essai), (Format::Csv, 30, false));
        assert_eq!(o.fichier, PathBuf::from("tarifs.csv"));
    }

    #[test]
    fn toutes_les_options() {
        let o = Options::try_parse_from([
            "import-tarifs",
            "--format",
            "json",
            "--marge",
            "45",
            "--essai",
            "t.json",
        ])
        .unwrap();
        assert_eq!((o.format, o.marge, o.essai), (Format::Json, 45, true));
    }

    #[test]
    fn les_refus_sont_precis() {
        let erreur = |args: &[&str]| Options::try_parse_from(args).unwrap_err().kind();
        assert_eq!(
            erreur(&["import-tarifs"]),
            ErrorKind::MissingRequiredArgument
        );
        assert_eq!(
            erreur(&["import-tarifs", "--marge", "250", "t.csv"]),
            ErrorKind::ValueValidation
        );
        assert_eq!(
            erreur(&["import-tarifs", "--format", "xml", "t.csv"]),
            ErrorKind::InvalidValue
        );
        assert_eq!(erreur(&["import-tarifs", "--help"]), ErrorKind::DisplayHelp);
    }

    #[test]
    fn la_description_est_valide() {
        // Vérifie à l'exécution la cohérence de la description (noms en double, etc.).
        use clap::CommandFactory;
        Options::command().debug_assert();
    }
}
```

{{% details title="Un indice" %}}
`#[derive(Parser)]` sur la structure, `#[arg(long)]` sur les options ; `value_parser!(u32).range(0..=200)` borne la marge. `Options::try_parse_from([…])` rend une erreur au lieu de quitter le programme.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::path::PathBuf;

use clap::{Parser, ValueEnum};

#[derive(Clone, Copy, Debug, PartialEq, ValueEnum)]
pub enum Format {
    Csv,
    Json,
}

/// Importe un fichier de tarifs fournisseur dans le catalogue.
#[derive(Debug, Parser)]
#[command(name = "import-tarifs")]
pub struct Options {
    /// Le fichier à importer.
    pub fichier: PathBuf,

    /// Le format du fichier.
    #[arg(long, value_enum, default_value_t = Format::Csv)]
    pub format: Format,

    /// La marge appliquée aux prix d'achat, en pourcentage.
    #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u32).range(0..=200))]
    pub marge: u32,

    /// Affiche ce qui serait importé, sans rien écrire.
    #[arg(long)]
    pub essai: bool,
}
```

La structure est à la fois la documentation et le contrat : les commentaires `///` deviennent l'aide de `--help`, les types et les attributs font la validation. `try_parse_from` est le moyen de tester une ligne de commande : il rend l'erreur, dont `kind()` distingue un argument manquant, une valeur hors bornes, une valeur inconnue ou une demande d'aide, sans lancer de processus. Le dernier test, `debug_assert`, vérifie la cohérence de la description elle-même, comme deux options au même nom : une erreur de programmeur, qui sinon n'apparaîtrait qu'à l'exécution.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi26_horizon::ligne_de_commande::
   test vi26_horizon::ligne_de_commande::tests::la_description_est_valide ... ok
   test vi26_horizon::ligne_de_commande::tests::les_refus_sont_precis ... ok
   test vi26_horizon::ligne_de_commande::tests::toutes_les_options ... ok
   test vi26_horizon::ligne_de_commande::tests::valeurs_par_defaut ... ok
   test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
