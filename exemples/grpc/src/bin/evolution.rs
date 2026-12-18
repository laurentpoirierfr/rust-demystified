//! Faire évoluer un message : ce qui reste compatible, et ce qui casse.

use prost::Message;

/// La version 1 d'un produit, telle que le serveur l'envoie aujourd'hui.
#[derive(Clone, PartialEq, Message)]
struct ProduitV1 {
    #[prost(string, tag = "1")]
    reference: String,
    #[prost(uint64, tag = "2")]
    prix_centimes: u64,
}

/// Version 2 : un champ ajouté, avec un numéro nouveau.
#[derive(Clone, PartialEq, Message)]
struct ProduitV2 {
    #[prost(string, tag = "1")]
    reference: String,
    #[prost(uint64, tag = "2")]
    prix_centimes: u64,
    #[prost(string, tag = "3")]
    devise: String,
}

/// Les champs renommés, mêmes numéros et mêmes types.
#[derive(Clone, PartialEq, Message)]
struct ProduitRenomme {
    #[prost(string, tag = "1")]
    code: String,
    #[prost(uint64, tag = "2")]
    prix: u64,
}

/// Le prix devenu une chaîne, au même numéro.
#[derive(Clone, PartialEq, Message)]
struct ProduitPrixTexte {
    #[prost(string, tag = "1")]
    reference: String,
    #[prost(string, tag = "2")]
    prix_centimes: String,
}

/// Le prix renuméroté : 3 au lieu de 2.
#[derive(Clone, PartialEq, Message)]
struct ProduitRenumerote {
    #[prost(string, tag = "1")]
    reference: String,
    #[prost(uint64, tag = "3")]
    prix_centimes: u64,
}

fn main() {
    let v1 = ProduitV1 {
        reference: "CAF-0042".into(),
        prix_centimes: 3490,
    }
    .encode_to_vec();
    let v2 = ProduitV2 {
        reference: "CAF-0042".into(),
        prix_centimes: 3490,
        devise: "EUR".into(),
    }
    .encode_to_vec();
    println!("-- un serveur v2 envoie à un client v1 (champ ajouté)");
    println!("   {:?}", ProduitV1::decode(&v2[..]));
    println!("-- un serveur v1 envoie à un client v2");
    println!("   {:?}", ProduitV2::decode(&v1[..]));
    println!("-- champs renommés, mêmes numéros");
    println!("   {:?}", ProduitRenomme::decode(&v1[..]));
    println!("-- prix devenu une chaîne, même numéro");
    println!("   {:?}", ProduitPrixTexte::decode(&v1[..]));
    println!("-- prix renuméroté de 2 à 3");
    println!("   {:?}", ProduitRenumerote::decode(&v1[..]));
}
