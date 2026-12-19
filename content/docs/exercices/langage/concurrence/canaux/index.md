---
title: "VI.13.3 Les colis par canal"
weight: 3
---

# VI.13.3 Les colis par canal

*Reprend le chapitre [II.13 La concurrence](../../../../langage/concurrence/) · `mpsc`, émetteurs clonés, fermeture*

## L'énoncé

Écrire `preparer(commandes: Vec<u32>, preparateurs: usize) -> Vec<Colis>`, qui répartit les commandes à tour de rôle entre des préparateurs sur des fils, chacun envoyant ses colis au poste d'expédition par un canal. Rendre tous les colis, triés par commande.

## Les tests à faire passer

Ils sont dans [`src/vi13_concurrence/canaux.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi13_concurrence/canaux.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tout_arrive_une_fois() {
        let colis = preparer((100..110).collect(), 3);
        let numeros: Vec<u32> = colis.iter().map(|c| c.commande).collect();
        assert_eq!(numeros, (100..110).collect::<Vec<_>>());
        // La répartition est fixe : la commande 104 est la cinquième, pour le préparateur 1.
        assert_eq!(
            colis[4],
            Colis {
                commande: 104,
                preparateur: 1
            }
        );
    }
}
```

{{% details title="Un indice" %}}
Chaque préparateur reçoit un clone de l'émetteur. La boucle de réception s'arrête quand **tous** les émetteurs ont disparu, y compris celui d'origine.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::sync::mpsc;
use std::thread;

/// Un colis prêt : le numéro de commande et le préparateur.
#[derive(Debug, PartialEq)]
pub struct Colis {
    pub commande: u32,
    pub preparateur: usize,
}

/// Répartit les commandes entre `preparateurs` fils, qui envoient chaque colis
/// prêt au poste d'expédition. Rend les colis, triés par commande.
pub fn preparer(commandes: Vec<u32>, preparateurs: usize) -> Vec<Colis> {
    let (envoi, reception) = mpsc::channel();
    for p in 0..preparateurs {
        let envoi = envoi.clone();
        let mine: Vec<u32> = commandes
            .iter()
            .copied()
            .skip(p)
            .step_by(preparateurs)
            .collect();
        thread::spawn(move || {
            for commande in mine {
                envoi
                    .send(Colis {
                        commande,
                        preparateur: p,
                    })
                    .expect("le poste d'expédition est fermé");
            }
        });
    }
    // Sans ce `drop`, le canal resterait ouvert par l'émetteur d'origine,
    // et la boucle de réception attendrait pour toujours.
    drop(envoi);
    let mut colis: Vec<Colis> = reception.into_iter().collect();
    colis.sort_by_key(|c| c.commande);
    colis
}
```

`mpsc` signifie plusieurs émetteurs, un seul récepteur : chaque fil emporte son clone, et `reception.into_iter()` reçoit jusqu'à ce que le dernier soit libéré. Les fils libèrent le leur en terminant ; l'émetteur d'origine reste dans la fonction, d'où le `drop(envoi)` explicite. Sans lui, le test ne finirait jamais. L'ordre d'arrivée dépend de l'ordonnanceur ; la répartition, elle, est fixe (`skip(p).step_by(preparateurs)`) : le tri final et le test ne dépendent donc pas de la machine.

Sortie du script [`demo.sh`](../portees/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi13_concurrence::canaux::
   test vi13_concurrence::canaux::tests::tout_arrive_une_fois ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- `thread::spawn` exige des données `'static` (E0521) ; `thread::scope` garantit que les fils finissent avant la fin de la portée, et autorise donc les emprunts.
- Vérifier et modifier sous le même verrou : la section critique couvre toute la décision, sinon deux clients achètent le même dernier article.
- Un canal se ferme quand le dernier émetteur disparaît : oublier de libérer l'émetteur d'origine laisse le récepteur attendre pour toujours.
