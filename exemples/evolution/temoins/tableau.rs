// array.into_iter() : des références en 2018, des valeurs en 2021.
fn type_de<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

fn main() {
    let prix = [3490, 200, 4900];
    let tous: Vec<_> = prix.into_iter().collect();
    println!("{:?} : {}", tous, type_de(&tous));
}
