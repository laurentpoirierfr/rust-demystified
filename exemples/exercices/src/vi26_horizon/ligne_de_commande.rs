//! VI.26.1 : l'outil d'import des tarifs, ses options décrites par clap.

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
