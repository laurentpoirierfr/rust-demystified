---
title: "III.4.3 Montants exacts et débit"
weight: 3
---

# III.4.3 Montants exacts et débit

## Les flottants perdent des centimes

JSON n'a qu'un type de nombre, et la plupart des bibliothèques le lisent en
flottant double précision. Un flottant ne représente pas exactement 0,10 :
il en garde l'approximation binaire la plus proche
([`src/bin/montants.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/serialisation/src/bin/montants.rs)).
Sortie du script [`demo.sh`](../json/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. montants exacts et débit
-- cargo run --release --bin montants
-- 0.10 + 0.20 en f64 = 0.30000000000000004
-- f64 : dix lignes à 0.10 = 0.9999999999999999 ; égal à 1.0 ? false
   réécrit : {"prix":0.9999999999999999}
```

Dix filtres à 0,10 € ne font pas 1 €. L'écart est infime, mais il suffit à
faire échouer une égalité, à décaler un arrondi, et à produire une facture
que la comptabilité refuse.

## Deux solutions exactes

- Des **centimes entiers** (`u64`), le choix de tout ce livre ;
- un **décimal** à virgule fixe, avec la crate `rust_decimal`, qui calcule
  en base 10.

Dans les deux cas, le JSON transporte le montant en **chaîne** : `"0.10"`.
Un nombre JSON serait lu en flottant par la plupart des autres langages,
avant même d'atteindre un type exact.

```text
-- Decimal : dix lignes à "0.10" = 1.00 ; égal à 1 ? true
   réécrit : {"prix":"1.00"}
-- Centimes : dix lignes à "0.10" = 1.00
   réécrit : {"prix":"1.00"}
   {"prix":"19.9"} : Err("montant invalide : \"19.9\" at line 1 column 14")
   {"prix":19.9} : Err("invalid type: floating point `19.9`, expected un montant en chaîne, comme \"34.90\" at line 1 column 12")
```

`Centimes` a son propre format, écrit à la main : `Serialize` l'écrit avec
`Display`, et un **visiteur** le lit
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/serialisation/src/lib.rs)) :

```rust
    fn visit_str<E: serde::de::Error>(self, texte: &str) -> Result<Centimes, E> {
        let invalide = || E::custom(format!("montant invalide : {texte:?}"));
        let (euros, cents) = texte.split_once('.').unwrap_or((texte, "00"));
        if cents.len() != 2 {
            return Err(invalide());
        }
        let euros: u64 = euros.parse().map_err(|_| invalide())?;
        let cents: u64 = cents.parse().map_err(|_| invalide())?;
        Ok(Centimes(euros * 100 + cents))
    }
```

Le format est strict : deux chiffres après le point, ou une erreur. Le
visiteur dit aussi ce qu'il attendait (`expecting`), et serde place ce texte
dans le message quand on lui donne un nombre.

Les grands entiers ont le même problème : JavaScript lit tout nombre JSON en
flottant, exact jusqu'à 2⁵³ seulement.

```text
-- identifiant 9007199254740993 lu comme un f64 : 9007199254740992
```

Un identifiant de commande de 64 bits envoyé à un navigateur doit lui aussi
voyager en chaîne.

## Lire sans copier

Désérialiser en `String` copie chaque chaîne du JSON dans une allocation.
Comme au [chapitre II.5](../../../langage/durees-de-vie/), un type peut
**emprunter** ses chaînes au texte source, s'il vit moins longtemps que lui
([`src/bin/debit.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/serialisation/src/bin/debit.rs)) :

```rust
struct CommandeEmpruntee<'a> {
    id: u64,
    client: &'a str,
    #[serde(borrow)]
    lignes: Vec<LigneEmpruntee<'a>>,
}
```

100 000 commandes de trois lignes, 30 Mo de JSON, deux exécutions :

```text
-- cargo run --release --bin debit
-- 100 000 commandes de 3 lignes
   écrire (to_string)                60 ms ·      19 allocations
   30 Mo de JSON
   relire, chaînes possédées         83 ms ·  700016 allocations
   relire, chaînes empruntées        55 ms ·  100016 allocations
   100000 et 100000 commandes relues
-- cargo run --release --bin debit
-- 100 000 commandes de 3 lignes
   écrire (to_string)                60 ms ·      19 allocations
   30 Mo de JSON
   relire, chaînes possédées         84 ms ·  700016 allocations
   relire, chaînes empruntées        54 ms ·  100016 allocations
   100000 et 100000 commandes relues
```

- **Écrire** 30 Mo prend 60 ms, soit 500 Mo/s, avec 19 allocations : les
  agrandissements de la chaîne de sortie.
- **Relire en chaînes possédées** : 7 allocations par commande (le client,
  les trois références, le vecteur de lignes, les chaînes du paiement).
- **Relire en chaînes empruntées** : une seule, le vecteur de lignes ; 35 %
  de temps en moins.

L'emprunt a une limite : une chaîne JSON qui contient un échappement
(`\"`, `\n`, `\u00e9`) doit être décodée, donc copiée, et ne peut pas être
empruntée ; `Cow<'a, str>` accepte les deux cas.

## Ce qu'il faut retenir du chapitre

- **serde sépare les types et les formats** : `derive` une fois, tous les
  formats ensuite, sans réflexion à l'exécution.
- **Les attributs règlent le contrat** : `rename_all`, `rename`, `default`,
  `skip_serializing_if`, `deny_unknown_fields`.
- **Les erreurs disent le champ et la position.** Un type sans `Serialize`
  est refusé à la compilation (E0277).
- **Les énumérations s'écrivent de quatre façons** : l'étiquette interne
  (`tag = "type"`) est la plus courante dans une API JSON.
- **Jamais de montant en `f64`** : dix fois 0,10 ne font pas 1. Centimes
  ou `Decimal`, transportés en chaîne ; de même pour les entiers au-delà
  de 2⁵³.
- **Emprunter au texte** : 7 fois moins d'allocations, 35 % plus rapide.
