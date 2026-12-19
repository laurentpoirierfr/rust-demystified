---
title: "VI.5.3 L'import sans copie"
weight: 3
---

# VI.5.3 L'import sans copie

*Reprend le chapitre [II.5 Les durées de vie](../../../../langage/durees-de-vie/) · structure avec `'a`, `split`, `filter_map`*

## L'énoncé

Le fichier de prix du fournisseur a une ligne par produit, « référence;nom;prix ». Écrire une structure `LigneImport<'a>` dont la référence et le nom empruntent le texte lu, `analyser(ligne: &str) -> Option<LigneImport<'_>>`, et `importer(texte: &str) -> Vec<LigneImport<'_>>`, qui ignore les lignes mal formées.

## Les tests à faire passer

Ils sont dans [`src/vi05_durees_de_vie/import.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi05_durees_de_vie/import.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const FICHIER: &str =
        "CAF-0042;Moulin à café manuel;3490\nligne abîmée\nTHE-0007 ; Théière en fonte ; 4590\n";

    #[test]
    fn deux_lignes_valides() {
        let lignes = importer(FICHIER);
        assert_eq!(lignes.len(), 2);
        assert_eq!(
            lignes[1],
            LigneImport {
                reference: "THE-0007",
                nom: "Théière en fonte",
                prix_centimes: 4590
            }
        );
    }

    #[test]
    fn rien_n_est_copie() {
        let lignes = importer(FICHIER);
        let debut = FICHIER.as_ptr() as usize;
        let nom = lignes[0].nom.as_ptr() as usize;
        assert!(nom >= debut && nom < debut + FICHIER.len());
    }

    #[test]
    fn champ_en_trop_refuse() {
        assert_eq!(analyser("CAF-0042;Moulin;3490;en trop"), None);
    }
}
```

{{% details title="Un indice" %}}
`split(';')` donne des `&str` qui pointent dans la ligne, et `trim()` aussi. `?` sur un `Option` arrête l'analyse dès qu'un champ manque.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Une ligne du fichier « référence;nom;prix », qui emprunte le texte lu.
#[derive(Debug, PartialEq)]
pub struct LigneImport<'a> {
    pub reference: &'a str,
    pub nom: &'a str,
    pub prix_centimes: u32,
}

/// Une ligne, ou `None` si elle est mal formée.
pub fn analyser(ligne: &str) -> Option<LigneImport<'_>> {
    let mut champs = ligne.split(';');
    let reference = champs.next()?.trim();
    let nom = champs.next()?.trim();
    let prix_centimes = champs.next()?.trim().parse().ok()?;
    if champs.next().is_some() {
        return None;
    }
    Some(LigneImport {
        reference,
        nom,
        prix_centimes,
    })
}

/// Les lignes valides du fichier, dans l'ordre.
pub fn importer(texte: &str) -> Vec<LigneImport<'_>> {
    texte.lines().filter_map(analyser).collect()
}
```

Aucune chaîne n'est allouée : `reference` et `nom` sont des tranches du texte d'origine, ce que vérifie le test `rien_n_est_copie` en comparant les adresses. `LigneImport<'_>` dans les signatures dit que le résultat emprunte l'argument : les lignes analysées ne peuvent pas survivre au texte. Pour les garder plus longtemps (dans un cache, ou après avoir fermé le fichier), il faudrait des `String` : c'est le compromis mesuré au chapitre II.5.

Sortie du script [`demo.sh`](../libelle/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi05_durees_de_vie::import::
   test vi05_durees_de_vie::import::tests::champ_en_trop_refuse ... ok
   test vi05_durees_de_vie::import::tests::deux_lignes_valides ... ok
   test vi05_durees_de_vie::import::tests::rien_n_est_copie ... ok
   test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Une fonction ne peut rendre une référence que vers ce qu'elle a reçu ; ce qu'elle crée, elle le rend par valeur (E0515).
- Une annotation `'a` ne change pas la durée de vie des données : elle dit au compilateur, et au lecteur, de quelles entrées la sortie peut venir (E0106).
- Une structure avec `'a` emprunte : l'import sans copie est possible tant que le texte source vit plus longtemps que les lignes analysées.
