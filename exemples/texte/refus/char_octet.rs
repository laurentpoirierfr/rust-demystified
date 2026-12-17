// Refusé : un char n'est pas un octet, et une String ne se construit pas
// à partir d'octets sans vérifier qu'ils sont en UTF-8.
fn main() {
    let initiale: u8 = 'É';
    let octets = vec![0x43, 0x61, 0x66, 0xC3];
    let nom: String = String::from(octets);
    println!("{initiale} {nom}");
}
