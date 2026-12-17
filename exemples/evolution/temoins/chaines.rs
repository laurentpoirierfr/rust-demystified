// Des `let` chaînés : plusieurs motifs et conditions dans un seul `if`.
fn remise(code: Option<&str>, total: u32) -> u32 {
    if let Some(code) = code
        && let Some(taux) = code.strip_prefix("SOLDES")
        && let Ok(taux) = taux.parse::<u32>()
        && total >= 5000
    {
        total * taux / 100
    } else {
        0
    }
}

fn main() {
    println!("{} {} {}", remise(Some("SOLDES20"), 8000), remise(Some("SOLDES20"), 3000), remise(None, 8000));
}
