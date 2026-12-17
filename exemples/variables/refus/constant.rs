// Refusé : un débordement que le compilateur voit à la compilation.
fn main() {
    let stock: u32 = 1;
    let reste = stock - 2;
    println!("{reste}");
}
