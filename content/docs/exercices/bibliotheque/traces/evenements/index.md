---
title: "VI.24.1 Le refus de paiement"
weight: 1
---

# VI.24.1 Le refus de paiement

*Reprend le chapitre [III.7 Les traces](../../../../bibliotheque/traces/) · `info!`, `warn!`, champs, texte et JSON*

## L'énoncé

Écrire `journaliser_paiement(numero_commande, montant_centimes, refus: Option<&str>)`, qui émet un événement `info` pour un paiement accepté et `warn` pour un refus, avec la commande, le montant et la raison en **champs**, et non dans le message.

## Les tests à faire passer

Ils sont dans [`src/vi24_traces/evenements.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi24_traces/evenements.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::journaliser_paiement;
    use crate::vi24_traces::capture::{en_json, en_texte};

    #[test]
    fn en_texte_pour_les_humains() {
        let texte = en_texte(|| journaliser_paiement(1042, 3490, Some("fonds insuffisants")));
        assert_eq!(
            texte.trim_end(),
            " WARN exercices::vi24_traces::evenements: paiement refusé numero_commande=1042 \
             montant_centimes=3490 raison=\"fonds insuffisants\""
        );
    }

    #[test]
    fn en_json_pour_les_machines() {
        let lignes = en_json(|| {
            journaliser_paiement(1041, 890, None);
            journaliser_paiement(1042, 3490, Some("fonds insuffisants"));
        });
        let refus: Vec<_> = lignes.iter().filter(|l| l["level"] == "WARN").collect();
        assert_eq!(refus.len(), 1);
        // Les champs sont typés : un nombre reste un nombre.
        assert_eq!(refus[0]["fields"]["numero_commande"], 1042);
        assert_eq!(refus[0]["fields"]["raison"], "fonds insuffisants");
    }
}
```

{{% details title="Un indice" %}}
`warn!(numero_commande, montant_centimes, raison, "paiement refusé")` : une variable nommée seule devient un champ du même nom. Le module `capture` des tests installe un abonné texte ou JSON pour la durée d'une closure.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use tracing::{info, warn};

/// Journalise l'issue d'un paiement, avec des champs plutôt qu'une phrase.
pub fn journaliser_paiement(numero_commande: u32, montant_centimes: u64, refus: Option<&str>) {
    match refus {
        None => info!(numero_commande, montant_centimes, "paiement accepté"),
        Some(raison) => warn!(numero_commande, montant_centimes, raison, "paiement refusé"),
    }
}
```

Le même événement donne, en texte, une ligne qu'un humain lit d'un coup d'œil, et, en JSON, un objet où `fields.numero_commande` vaut le nombre 1042, pas une chaîne : un outil de recherche peut filtrer les refus d'une commande sans expression régulière. Le message reste fixe (« paiement refusé ») et sert à regrouper les événements de même nature. La cible, ici `exercices::vi24_traces::evenements`, est le chemin du module : c'est elle que filtre `RUST_LOG=exercices::vi24_traces=warn`. `with_default` installe l'abonné pour le seul fil du test : les tests restent indépendants.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi24_traces::evenements::
   test vi24_traces::evenements::tests::en_json_pour_les_machines ... ok
   test vi24_traces::evenements::tests::en_texte_pour_les_humains ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
