---
title: "VI.26.2 Les numéros dans les messages"
weight: 2
---

# VI.26.2 Les numéros dans les messages

*Reprend le chapitre [III.9 Tour d'horizon](../../../../bibliotheque/horizon/) · `Regex`, groupes nommés, `LazyLock`, `replace_all`*

## L'énoncé

Écrire `numeros_cites(message) -> Vec<(u16, u32)>`, qui retrouve les numéros de commande « CMD-2026-001042 » cités dans un message de client, sans doublons, et `masquer_telephones(message) -> String`, qui remplace les numéros de téléphone français par « [téléphone] » avant l'archivage.

## Les tests à faire passer

Ils sont dans [`src/vi26_horizon/motifs.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi26_horizon/motifs.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const MESSAGE: &str = "Bonjour, ma commande CMD-2026-001042 n'est pas arrivée, \
                           contrairement à CMD-2026-000987. Je répète : CMD-2026-001042. \
                           Pas XCMD-2026-000001 ni CMD-2026-12. Appelez-moi au 06 12 34 56 78.";

    #[test]
    fn les_numeros() {
        assert_eq!(numeros_cites(MESSAGE), [(2026, 1042), (2026, 987)]);
    }

    #[test]
    fn les_telephones() {
        assert!(masquer_telephones(MESSAGE).ends_with("Appelez-moi au [téléphone]."));
        assert_eq!(
            masquer_telephones("0612345678 ou 01.23.45.67.89"),
            "[téléphone] ou [téléphone]"
        );
    }
}
```

{{% details title="Un indice" %}}
`(?<annee>20\d{2})` nomme un groupe, lu par `c["annee"]`. `\b` marque une limite de mot : il refuse « XCMD-… » et un numéro tronqué. Une `static` avec `LazyLock` compile le motif au premier usage.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::sync::LazyLock;

use regex::Regex;

/// « CMD-2026-001042 », compilé une seule fois, au premier usage.
static NUMERO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bCMD-(?<annee>20\d{2})-(?<rang>\d{6})\b").expect("motif valide")
});

/// Les numéros cités dans un message, sans doublons, dans l'ordre : (année, rang).
pub fn numeros_cites(message: &str) -> Vec<(u16, u32)> {
    let mut vus = Vec::new();
    for c in NUMERO.captures_iter(message) {
        let n = (
            c["annee"].parse().expect("quatre chiffres"),
            c["rang"].parse().expect("six chiffres"),
        );
        if !vus.contains(&n) {
            vus.push(n);
        }
    }
    vus
}

/// Masque les numéros de téléphone français avant d'archiver le message.
pub fn masquer_telephones(message: &str) -> String {
    static TELEPHONE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b0[1-9](?:[ .]?\d{2}){4}\b").expect("motif valide"));
    TELEPHONE.replace_all(message, "[téléphone]").into_owned()
}
```

Compiler un motif coûte bien plus que l'appliquer : `LazyLock` le fait une seule fois, au premier appel, même depuis plusieurs fils. Les `\b` évitent les faux positifs que le message de test contient exprès : « XCMD-2026-000001 », précédé d'une lettre, et « CMD-2026-12 », trop court. Le moteur de la crate regex garantit un temps linéaire en la taille du texte, quel que soit le motif : un message malveillant ne peut pas bloquer le service, ce que montre le chapitre III.9. Le motif du téléphone accepte espaces, points ou rien entre les paires de chiffres.

Sortie du script [`demo.sh`](../ligne-de-commande/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi26_horizon::motifs::
   test vi26_horizon::motifs::tests::les_numeros ... ok
   test vi26_horizon::motifs::tests::les_telephones ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
