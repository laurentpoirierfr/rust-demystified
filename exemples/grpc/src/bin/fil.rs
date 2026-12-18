//! Un message protobuf, octet par octet, comparé à son équivalent JSON.

use grpc::stock::Niveau;
use prost::Message;

fn afficher(titre: &str, niveau: &Niveau) {
    let octets = niveau.encode_to_vec();
    let json = serde_json::to_vec(niveau).unwrap();
    println!("-- {titre}");
    println!(
        "   protobuf {:>2} octets : {}",
        octets.len(),
        octets
            .iter()
            .map(|o| format!("{o:02x}"))
            .collect::<Vec<_>>()
            .join(" ")
    );
    println!(
        "   JSON     {:>2} octets : {}",
        json.len(),
        String::from_utf8_lossy(&json)
    );
}

fn main() {
    afficher(
        "Niveau { CAF-0042, 1 disponible, 3490 centimes }",
        &Niveau {
            reference: "CAF-0042".into(),
            disponible: 1,
            prix_centimes: 3490,
        },
    );
    afficher(
        "Niveau { CAF-0042, 0 disponible, 3490 centimes }",
        &Niveau {
            reference: "CAF-0042".into(),
            disponible: 0,
            prix_centimes: 3490,
        },
    );
    let catalogue: Vec<Niveau> = (0..1000)
        .map(|i| Niveau {
            reference: format!("REF-{i:05}"),
            disponible: i % 50,
            prix_centimes: 990 + 10 * i as u64,
        })
        .collect();
    // Chaque message précédé de sa longueur, comme dans un flux gRPC.
    let protobuf: usize = catalogue
        .iter()
        .map(|n| n.encode_length_delimited_to_vec().len())
        .sum();
    let json = serde_json::to_vec(&catalogue).unwrap().len();
    println!(
        "-- 1000 niveaux : protobuf {protobuf} octets, JSON {json} octets ({:.1} fois plus)",
        json as f64 / protobuf as f64
    );
}
