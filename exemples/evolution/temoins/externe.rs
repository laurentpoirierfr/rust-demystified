// Une fonction C, une variable d'environnement, un symbole exporté.
extern "C" {
    fn abs(x: i32) -> i32;
}

#[no_mangle]
pub extern "C" fn total_centimes(a: u32, b: u32) -> u32 {
    a + b
}

fn main() {
    std::env::set_var("BOUTIQUE_DEVISE", "EUR");
    let ecart = unsafe { abs(-150) };
    println!("écart {} ; devise {} ; total {}", ecart, std::env::var("BOUTIQUE_DEVISE").unwrap(), total_centimes(3490, 200));
}
