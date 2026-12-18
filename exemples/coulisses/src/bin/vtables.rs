//! Ce que contient un pointeur vers un objet trait, et sa vtable.

use std::fmt::Debug;
use std::mem::size_of;

trait Paiement {
    fn payer(&self, centimes: u64) -> String;
    fn nom(&self) -> &'static str;
}

struct Carte {
    numero: [u8; 16],
    expiration: u16,
}

#[derive(Debug)]
struct Especes;

struct Virement {
    iban: String,
}

impl Paiement for Carte {
    fn payer(&self, centimes: u64) -> String {
        let fin = String::from_utf8_lossy(&self.numero[12..]);
        format!(
            "{centimes} centimes sur la carte …{fin} ({})",
            self.expiration
        )
    }
    fn nom(&self) -> &'static str {
        "carte"
    }
}

impl Paiement for Especes {
    fn payer(&self, centimes: u64) -> String {
        format!("{centimes} centimes en espèces")
    }
    fn nom(&self) -> &'static str {
        "espèces"
    }
}

impl Paiement for Virement {
    fn payer(&self, centimes: u64) -> String {
        format!("{centimes} centimes par virement depuis {}", self.iban)
    }
    fn nom(&self) -> &'static str {
        "virement"
    }
}

impl Debug for Carte {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Carte(…{})", String::from_utf8_lossy(&self.numero[12..]))
    }
}

/// Un moyen de paiement qu'on peut aussi afficher : deux traits parents.
trait Moyen: Paiement + Debug {}
impl Moyen for Carte {}

/// Les deux mots d'un pointeur large : l'adresse de la valeur, et celle de la vtable.
fn mots(p: &dyn Paiement) -> [usize; 2] {
    // Une observation, pas une garantie : la disposition d'un pointeur large et
    // d'une vtable n'est pas stabilisée.
    unsafe { std::mem::transmute::<&dyn Paiement, [usize; 2]>(p) }
}

fn examiner<T: Paiement>(nom: &str, valeur: &T) {
    let p: &dyn Paiement = valeur;
    let [donnees, vtable] = mots(p);
    let entrees = unsafe { std::slice::from_raw_parts(vtable as *const usize, 5) };
    println!("-- &dyn Paiement vers {nom}");
    println!(
        "   mot 1, la valeur : {}",
        if donnees == valeur as *const T as usize {
            "l'adresse de la valeur"
        } else {
            "?"
        }
    );
    println!(
        "   vtable[0] destructeur : {}",
        if entrees[0] == 0 {
            "aucun (pointeur nul)"
        } else {
            "une fonction"
        }
    );
    println!(
        "   vtable[1] taille      : {} (size_of : {})",
        entrees[1],
        size_of::<T>()
    );
    println!(
        "   vtable[2] alignement  : {} (align_of : {})",
        entrees[2],
        std::mem::align_of::<T>()
    );
    println!(
        "   vtable[3] payer       : {}",
        entrees[3] == <T as Paiement>::payer as fn(&T, u64) -> String as usize
    );
    println!(
        "   vtable[4] nom         : {}",
        entrees[4] == <T as Paiement>::nom as fn(&T) -> &'static str as usize
    );
    // L'appel dynamique, fait à la main : ce que le compilateur génère pour p.payer(…).
    let payer: fn(*const (), u64) -> String = unsafe { std::mem::transmute(entrees[3]) };
    println!(
        "   appel à la main par vtable[3] : {}",
        payer(donnees as *const (), 4990)
    );
    println!("   appel normal p.payer(4990)    : {}", p.payer(4990));
}

fn main() {
    println!("-- tailles des pointeurs");
    println!(
        "   &Carte {}, &dyn Paiement {}, Box<dyn Paiement> {}, &[u8] {}, &str {}",
        size_of::<&Carte>(),
        size_of::<&dyn Paiement>(),
        size_of::<Box<dyn Paiement>>(),
        size_of::<&[u8]>(),
        size_of::<&str>()
    );
    let carte = Carte {
        numero: *b"4970101234564242",
        expiration: 1228,
    };
    examiner("Carte", &carte);
    examiner("Especes", &Especes);
    examiner(
        "Virement",
        &Virement {
            iban: "FR76 3000 6000 0112 3456 7890 189".into(),
        },
    );
    let moyen: &dyn Moyen = &carte;
    let paiement: &dyn Paiement = moyen; // conversion vers un trait parent (Rust 1.86)
    println!(
        "-- &dyn Moyen vers &dyn Paiement : {}, {:?}",
        paiement.nom(),
        moyen
    );
    let vtable_moyen = unsafe { std::mem::transmute::<&dyn Moyen, [usize; 2]>(moyen) }[1];
    println!(
        "   vtable : celle de &dyn Paiement direct ? {}",
        mots(paiement)[1] == mots(&carte)[1]
    );
    println!(
        "   vtable : celle de &dyn Moyen ? {}",
        mots(paiement)[1] == vtable_moyen
    );
}
