// Des gardes `if let` dans un match.
fn remise(code: Option<&str>) -> u32 {
    match code {
        Some(c) if let Some(taux) = c.strip_prefix("SOLDES") && let Ok(t) = taux.parse::<u32>() => t,
        Some("FIDELE") => 5,
        _ => 0,
    }
}

fn main() {
    println!("{} {} {} {}", remise(Some("SOLDES20")), remise(Some("SOLDESXX")), remise(Some("FIDELE")), remise(None));
}
