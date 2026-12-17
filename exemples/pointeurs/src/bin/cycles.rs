//! L'arbre des catégories : un cycle de Rc fuit, Weak le corrige.

use pointeurs::{Categorie, CategorieFuyante, liberees};
use std::rc::Rc;

fn main() {
    println!("-- avec un parent Rc");
    {
        let cuisine = CategorieFuyante::new("Cuisine");
        let cafe = CategorieFuyante::new("Café");
        let moulins = CategorieFuyante::new("Moulins");
        CategorieFuyante::ajouter(&cafe, moulins);
        CategorieFuyante::ajouter(&cuisine, Rc::clone(&cafe));
        println!(
            "   strong_count : Cuisine {}, Café {}",
            Rc::strong_count(&cuisine),
            Rc::strong_count(&cafe)
        );
        println!("   fin du bloc : les trois variables sont détruites");
    }
    println!("   catégories libérées : {} sur 3", liberees());

    println!("-- 100 000 arbres de 3 catégories, avec un parent Rc");
    let avant = liberees();
    for _ in 0..100_000 {
        let cuisine = CategorieFuyante::new("Cuisine");
        let cafe = CategorieFuyante::new("Café");
        CategorieFuyante::ajouter(&cafe, CategorieFuyante::new("Moulins"));
        CategorieFuyante::ajouter(&cuisine, cafe);
    }
    println!("   catégories libérées : {} sur 300000", liberees() - avant);

    println!("-- avec un parent Weak");
    let avant = liberees();
    {
        let cuisine = Categorie::new("Cuisine");
        let cafe = Categorie::new("Café");
        let moulins = Categorie::new("Moulins");
        Categorie::ajouter(&cafe, Rc::clone(&moulins));
        Categorie::ajouter(&cuisine, Rc::clone(&cafe));
        println!("   chemin : {}", moulins.chemin());
        println!(
            "   Café : strong_count {}, weak_count {}",
            Rc::strong_count(&cafe),
            Rc::weak_count(&cafe)
        );
        drop(cuisine);
        println!(
            "   après drop(cuisine) : chemin de Moulins = {}",
            moulins.chemin()
        );
    }
    println!("   catégories libérées : {} sur 3", liberees() - avant);

    println!("-- 100 000 arbres de 3 catégories, avec un parent Weak");
    let avant = liberees();
    for _ in 0..100_000 {
        let cuisine = Categorie::new("Cuisine");
        let cafe = Categorie::new("Café");
        Categorie::ajouter(&cafe, Categorie::new("Moulins"));
        Categorie::ajouter(&cuisine, cafe);
    }
    println!("   catégories libérées : {} sur 300000", liberees() - avant);
}
