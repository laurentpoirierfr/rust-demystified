// Refusé : le point-virgule fait du calcul une instruction, et le bloc ne
// rend plus rien.
fn frais_france(grammes: u32) -> u32 {
    if grammes <= 500 { 490 } else { 690 };
}

fn main() {
    println!("{}", frais_france(300));
}
