// VI.2.1, le code de départ.
fn frais_port(total_centimes: u32) -> u32 {
    if total_centimes >= 5000 {
        0
    } else {
        490;
    }
}

fn main() {
    println!("{}", frais_port(1200));
}
