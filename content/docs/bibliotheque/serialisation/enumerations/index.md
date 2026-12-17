---
title: "III.4.2 Les énumérations"
weight: 2
---

# III.4.2 Les énumérations

## Quatre représentations

JSON n'a pas d'énumérations avec données. serde propose quatre façons de les
écrire, au choix du contrat d'interface
([`src/bin/representations.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/serialisation/src/bin/representations.rs)).
Sortie du script [`demo.sh`](../json/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. les énumérations
-- cargo run --release --bin representations
-- par défaut (étiquette externe)
   {"Carte":{"derniers_chiffres":"9012"}}
   "Especes"
-- #[serde(tag = "type")] (étiquette interne)
   {"type":"Carte","derniers_chiffres":"9012"}
   {"type":"Especes"}
-- #[serde(tag = "type", content = "details")] (étiquette adjacente)
   {"type":"Carte","details":{"derniers_chiffres":"9012"}}
   {"type":"Especes"}
-- #[serde(untagged)] (sans étiquette)
   {"derniers_chiffres":"9012"}
   null
```

| Représentation | Forme | Quand |
|---|---|---|
| externe (par défaut) | `{"Carte": {…}}` | entre programmes Rust ; peu naturelle ailleurs |
| interne, `tag = "type"` | `{"type": "Carte", …}` | la forme la plus courante des API JSON |
| adjacente | `{"type": "Carte", "details": {…}}` | quand les données ne sont pas un objet |
| sans étiquette | `{…}` | lire un format existant ; à éviter pour un nouveau contrat |

Sans étiquette, la variante n'est pas écrite : serde la retrouve à la
lecture en essayant chaque variante dans l'ordre, jusqu'à la première qui
convient. C'est plus lent, les messages d'erreur ne disent plus pourquoi
rien ne convient, et deux variantes de même forme sont indiscernables.
`Especes`, sans données, devient `null`.

## Le contrat de la boutique

La commande utilise l'étiquette interne, et des noms en `snake_case` :

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Paiement {
    Carte { derniers_chiffres: String },
    Virement { iban: String },
    BonAchat { code: String, montant: Centimes },
}
```

C'est la forme qu'un service TypeScript décrit par un type union
discriminé (`{ type: "carte"; derniers_chiffres: string } | …`), et un
service Java par `@JsonTypeInfo`. Un `type` inconnu est refusé avec la
liste des valeurs attendues (« unknown variant `cheque`, expected one of
`carte`, `virement`, `bon_achat` », [page précédente](../json/)).

L'énumération garde côté Rust tout ce qu'elle apporte (chapitre II.6) : un
`match` exhaustif sur le moyen de paiement, et l'impossibilité d'un
virement avec un numéro de carte.
