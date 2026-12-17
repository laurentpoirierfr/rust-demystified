//! `#[derive(Fiche)]` : génère une méthode `fiche()` qui affiche chaque champ
//! sur une ligne, `nom : valeur`. Une étiquette `#[fiche(masque)]` cache un
//! champ.

use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input};

#[proc_macro_derive(Fiche, attributes(fiche))]
pub fn derive_fiche(entree: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(entree as DeriveInput);
    let nom = &ast.ident;

    let champs = match &ast.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(champs) => &champs.named,
            _ => {
                return syn::Error::new_spanned(
                    nom,
                    "Fiche : seulement pour une structure à champs nommés",
                )
                .to_compile_error()
                .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(
                nom,
                "Fiche : seulement pour une structure, pas une énumération ni une union",
            )
            .to_compile_error()
            .into();
        }
    };

    let lignes = champs.iter().map(|champ| {
        let ident = champ.ident.as_ref().unwrap();
        let libelle = ident.to_string();
        let masque = champ.attrs.iter().any(|a| {
            a.path().is_ident("fiche") && a.parse_args::<syn::Ident>().is_ok_and(|i| i == "masque")
        });
        if masque {
            quote! { lignes.push(format!("{} : ***", #libelle)); }
        } else {
            quote! { lignes.push(format!("{} : {:?}", #libelle, self.#ident)); }
        }
    });

    let titre = nom.to_string();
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
}
