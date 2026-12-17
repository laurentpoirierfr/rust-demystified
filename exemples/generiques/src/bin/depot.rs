//! Un dépôt de produits et un dépôt de clients, avec le même code.

use generiques::{Client, Depot, Id, Produit, plus_grand};

fn main() {
    let mut produits: Depot<Produit> = Depot::default();
    let mut clients = Depot::<Client>::default();

    let moulin = produits.ajouter(Produit {
        id: 1,
        nom: "Moulin".into(),
        centimes: 3490,
    });
    produits.ajouter(Produit {
        id: 2,
        nom: "Filtre".into(),
        centimes: 20,
    });
    produits.ajouter(Produit {
        id: 3,
        nom: "Théière".into(),
        centimes: 2450,
    });
    let alice = clients.ajouter(Client {
        id: 1,
        nom: "Alice".into(),
        ville: "Lyon".into(),
    });
    clients.ajouter(Client {
        id: 2,
        nom: "Bruno".into(),
        ville: "Lille".into(),
    });

    println!("-- {} produits, {} clients", produits.len(), clients.len());
    println!(
        "   produit {moulin:?} : {}",
        produits.trouver(moulin).unwrap().nom
    );
    println!(
        "   client {alice:?} : {}",
        clients.trouver(alice).unwrap().nom
    );
    println!("   {}", produits.trouver(Id::new(9)).unwrap_err());
    println!("   {}", clients.trouver(Id::new(9)).unwrap_err());

    let chers = produits.filtrer(|p| p.centimes > 1000);
    println!(
        "-- produits à plus de 10 € : {:?}",
        chers.iter().map(|p| &p.nom).collect::<Vec<_>>()
    );
    let lyonnais = clients.filtrer(|c| c.ville == "Lyon");
    println!(
        "-- clients à Lyon : {:?}",
        lyonnais.iter().map(|c| &c.nom).collect::<Vec<_>>()
    );
    println!("-- inventaire des clients :\n   {}", clients.inventaire());

    println!("-- plus_grand(3490, 2450) = {}", plus_grand(3490, 2450));
    println!(
        "-- plus_grand(\"Moulin\", \"Filtre\") = {}",
        plus_grand("Moulin", "Filtre")
    );
    println!(
        "-- taille : Id<Produit> {} octets, u32 {} octets",
        size_of::<Id<Produit>>(),
        size_of::<u32>()
    );
}
