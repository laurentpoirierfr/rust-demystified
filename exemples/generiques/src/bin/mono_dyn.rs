//! Monomorphisation : 60 types de lignes, la même fonction avec dyn.
//! Généré par une macro : chaque type a son propre champ et son propre prix.

use std::collections::HashMap;
use std::hint::black_box;

pub trait Montant {
    fn centimes(&self) -> u64;
}

macro_rules! types {
    ($($nom:ident = $prix:expr),* $(,)?) => {
        $(
            pub struct $nom { quantite: u64 }
            impl Montant for $nom {
                fn centimes(&self) -> u64 { self.quantite * $prix }
            }
        )*
    };
}
types! {
    T00 = 100,
    T01 = 107,
    T02 = 114,
    T03 = 121,
    T04 = 128,
    T05 = 135,
    T06 = 142,
    T07 = 149,
    T08 = 156,
    T09 = 163,
    T10 = 170,
    T11 = 177,
    T12 = 184,
    T13 = 191,
    T14 = 198,
    T15 = 205,
    T16 = 212,
    T17 = 219,
    T18 = 226,
    T19 = 233,
    T20 = 240,
    T21 = 247,
    T22 = 254,
    T23 = 261,
    T24 = 268,
    T25 = 275,
    T26 = 282,
    T27 = 289,
    T28 = 296,
    T29 = 303,
    T30 = 310,
    T31 = 317,
    T32 = 324,
    T33 = 331,
    T34 = 338,
    T35 = 345,
    T36 = 352,
    T37 = 359,
    T38 = 366,
    T39 = 373,
    T40 = 380,
    T41 = 387,
    T42 = 394,
    T43 = 401,
    T44 = 408,
    T45 = 415,
    T46 = 422,
    T47 = 429,
    T48 = 436,
    T49 = 443,
    T50 = 450,
    T51 = 457,
    T52 = 464,
    T53 = 471,
    T54 = 478,
    T55 = 485,
    T56 = 492,
    T57 = 499,
    T58 = 506,
    T59 = 513,
}

/// Trie les lignes par montant, les regroupe par tranche de 10 €, et rend
/// le total, la médiane et le nombre de tranches.
#[inline(never)]
fn resume(lignes: &mut [&dyn Montant]) -> (u64, u64, u64) {
    lignes.sort_by_key(|l| l.centimes());
    let mut tranches: HashMap<u64, Vec<&&dyn Montant>> = HashMap::new();
    for l in lignes.iter() {
        tranches.entry(l.centimes() / 1000).or_default().push(l);
    }
    let total = lignes.iter().map(|l| l.centimes()).sum();
    let mediane = lignes[lignes.len() / 2].centimes();
    (total, mediane, tranches.len() as u64)
}

fn main() {
    let mut total = 0;
    total += resume(&mut [
        &T00 {
            quantite: black_box(3),
        },
        &T00 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T01 {
            quantite: black_box(3),
        },
        &T01 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T02 {
            quantite: black_box(3),
        },
        &T02 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T03 {
            quantite: black_box(3),
        },
        &T03 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T04 {
            quantite: black_box(3),
        },
        &T04 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T05 {
            quantite: black_box(3),
        },
        &T05 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T06 {
            quantite: black_box(3),
        },
        &T06 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T07 {
            quantite: black_box(3),
        },
        &T07 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T08 {
            quantite: black_box(3),
        },
        &T08 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T09 {
            quantite: black_box(3),
        },
        &T09 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T10 {
            quantite: black_box(3),
        },
        &T10 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T11 {
            quantite: black_box(3),
        },
        &T11 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T12 {
            quantite: black_box(3),
        },
        &T12 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T13 {
            quantite: black_box(3),
        },
        &T13 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T14 {
            quantite: black_box(3),
        },
        &T14 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T15 {
            quantite: black_box(3),
        },
        &T15 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T16 {
            quantite: black_box(3),
        },
        &T16 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T17 {
            quantite: black_box(3),
        },
        &T17 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T18 {
            quantite: black_box(3),
        },
        &T18 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T19 {
            quantite: black_box(3),
        },
        &T19 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T20 {
            quantite: black_box(3),
        },
        &T20 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T21 {
            quantite: black_box(3),
        },
        &T21 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T22 {
            quantite: black_box(3),
        },
        &T22 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T23 {
            quantite: black_box(3),
        },
        &T23 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T24 {
            quantite: black_box(3),
        },
        &T24 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T25 {
            quantite: black_box(3),
        },
        &T25 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T26 {
            quantite: black_box(3),
        },
        &T26 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T27 {
            quantite: black_box(3),
        },
        &T27 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T28 {
            quantite: black_box(3),
        },
        &T28 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T29 {
            quantite: black_box(3),
        },
        &T29 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T30 {
            quantite: black_box(3),
        },
        &T30 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T31 {
            quantite: black_box(3),
        },
        &T31 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T32 {
            quantite: black_box(3),
        },
        &T32 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T33 {
            quantite: black_box(3),
        },
        &T33 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T34 {
            quantite: black_box(3),
        },
        &T34 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T35 {
            quantite: black_box(3),
        },
        &T35 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T36 {
            quantite: black_box(3),
        },
        &T36 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T37 {
            quantite: black_box(3),
        },
        &T37 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T38 {
            quantite: black_box(3),
        },
        &T38 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T39 {
            quantite: black_box(3),
        },
        &T39 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T40 {
            quantite: black_box(3),
        },
        &T40 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T41 {
            quantite: black_box(3),
        },
        &T41 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T42 {
            quantite: black_box(3),
        },
        &T42 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T43 {
            quantite: black_box(3),
        },
        &T43 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T44 {
            quantite: black_box(3),
        },
        &T44 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T45 {
            quantite: black_box(3),
        },
        &T45 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T46 {
            quantite: black_box(3),
        },
        &T46 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T47 {
            quantite: black_box(3),
        },
        &T47 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T48 {
            quantite: black_box(3),
        },
        &T48 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T49 {
            quantite: black_box(3),
        },
        &T49 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T50 {
            quantite: black_box(3),
        },
        &T50 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T51 {
            quantite: black_box(3),
        },
        &T51 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T52 {
            quantite: black_box(3),
        },
        &T52 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T53 {
            quantite: black_box(3),
        },
        &T53 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T54 {
            quantite: black_box(3),
        },
        &T54 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T55 {
            quantite: black_box(3),
        },
        &T55 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T56 {
            quantite: black_box(3),
        },
        &T56 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T57 {
            quantite: black_box(3),
        },
        &T57 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T58 {
            quantite: black_box(3),
        },
        &T58 { quantite: 1 },
    ])
    .0;
    total += resume(&mut [
        &T59 {
            quantite: black_box(3),
        },
        &T59 { quantite: 1 },
    ])
    .0;
    println!("total {total}");
}
