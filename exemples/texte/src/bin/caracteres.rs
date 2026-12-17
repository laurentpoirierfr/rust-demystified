//! Caractères, graphèmes, normalisation et casse.

use texte::cle;
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

fn decrire(nom: &str, s: &str) {
    println!(
        "   {nom:<10} {:>2} octets · {:>2} char · {:>2} graphèmes · {:?}",
        s.len(),
        s.chars().count(),
        s.graphemes(true).count(),
        s.chars()
            .map(|c| format!("U+{:04X}", c as u32))
            .collect::<Vec<_>>()
    );
}

fn main() {
    // Le même mot, saisi par deux claviers : é précomposé, ou e + accent.
    let compose = "Caf\u{e9}";
    let decompose = "Cafe\u{301}";
    println!("-- « {compose} » et « {decompose} »");
    decrire("composé", compose);
    decrire("décomposé", decompose);
    println!("   égaux ? {}", compose == decompose);
    println!(
        "   après NFC : égaux ? {}",
        compose.nfc().eq(decompose.nfc())
    );
    println!(
        "   clé de recherche : {:?} et {:?}",
        cle(compose),
        cle(decompose)
    );

    println!("-- graphèmes");
    decrire("drapeau", "🇫🇷");
    decrire("famille", "👨‍👩‍👧");
    let inverse: String = decompose.chars().rev().collect();
    let inverse_graphemes: String = decompose.graphemes(true).rev().collect();
    println!(
        "   « {decompose} » inversé par char : « {inverse} », par graphème : « {inverse_graphemes} »"
    );

    println!("-- octets et UTF-8");
    let octets = vec![0x43, 0x61, 0x66, 0xC3];
    println!(
        "   String::from_utf8({octets:02X?}) = {:?}",
        String::from_utf8(octets.clone())
    );
    println!(
        "   String::from_utf8_lossy(…) = {:?}",
        String::from_utf8_lossy(&octets)
    );
    println!(
        "   'é'.len_utf8() = {}, 'é' as u32 = {}, char::from_u32(0xE9) = {:?}",
        'é'.len_utf8(),
        'é' as u32,
        char::from_u32(0xE9)
    );

    println!("-- casse");
    for mot in ["Straße", "ǆemper", "İstanbul", "ΣΟΦΟΣ"] {
        println!(
            "   {mot:<9} majuscules {:<10} minuscules {}",
            mot.to_uppercase(),
            mot.to_lowercase()
        );
    }
    println!(
        "   'ß'.to_uppercase() rend {} caractères",
        'ß'.to_uppercase().count()
    );
    println!(
        "   eq_ignore_ascii_case(\"CAFÉ\", \"café\") = {}",
        "CAFÉ".eq_ignore_ascii_case("café")
    );
    println!(
        "   to_lowercase(\"CAFÉ\") == \"café\" : {}",
        "CAFÉ".to_lowercase() == "café"
    );
}
