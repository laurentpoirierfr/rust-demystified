// Une fonctionnalité instable : acceptée par nightly seulement.
#![feature(try_blocks)]

fn main() {
    let total: Result<u32, std::num::ParseIntError> = try {
        "3490".parse::<u32>()? + "200".parse::<u32>()?
    };
    println!("{:?}", total);
}
