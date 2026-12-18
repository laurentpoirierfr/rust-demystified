//! aws-lc-rs compile une bibliothèque cryptographique écrite en C.

fn main() {
    let empreinte = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, b"moulin");
    println!("{empreinte:?}");
}
