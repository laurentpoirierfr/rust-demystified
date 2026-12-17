// Refusé : deux références en entrée, une en sortie ; le compilateur ne
// devine pas à laquelle le résultat emprunte.
fn plus_long(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", plus_long("Moulin", "Filtre"));
}
