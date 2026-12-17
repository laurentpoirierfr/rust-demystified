---
title: "II.10.3 Boucle ou itérateurs : le coût"
weight: 3
---

# II.10.3 Boucle ou itérateurs : le coût

## Les deux versions

Le chiffre d'affaires d'une catégorie, en boucle, comme on l'écrirait en C
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/iterateurs/src/lib.rs)) :

```rust
pub fn ca_boucle(ventes: &[Vente], categorie: u8) -> u64 {
    let mut total: u64 = 0;
    let mut i = 0;
    while i < ventes.len() {
        let v = &ventes[i];
        if v.categorie == categorie && !v.remboursee {
            total += v.quantite as u64 * v.centimes as u64;
        }
        i += 1;
    }
    total
}
```

Et en itérateurs :

```rust
pub fn ca_iterateurs(ventes: &[Vente], categorie: u8) -> u64 {
    ventes
        .iter()
        .filter(|v| v.categorie == categorie && !v.remboursee)
        .map(|v| v.quantite as u64 * v.centimes as u64)
        .sum()
}
```

La seconde version appelle trois méthodes et deux fermetures. Naïvement, on
s'attend à un surcoût : des appels de fonction, des objets intermédiaires.

## Le temps

Le programme
[`src/bin/cout.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/iterateurs/src/bin/cout.rs)
calcule le chiffre d'affaires des 8 catégories sur 10 millions de ventes,
avec chaque version, meilleur de 5 passages, trois exécutions. Sortie du
script [`demo.sh`](../fermetures/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 3. boucle ou itérateurs : le coût
-- cargo run --release --bin cout
   boucle      total 74142594035 · 121.8 ms
   itérateurs  total 74142594035 · 119.4 ms
-- cargo run --release --bin cout
   boucle      total 74142594035 · 119.5 ms
   itérateurs  total 74142594035 · 119.4 ms
-- cargo run --release --bin cout
   boucle      total 74142594035 · 120.3 ms
   itérateurs  total 74142594035 · 120.4 ms
```

Les écarts, dans un sens ou dans l'autre, sont du bruit de mesure : moins de
2 %, et d'une exécution à l'autre le gagnant change.

## Le code machine

Le temps ne dit pas pourquoi. Le code assembleur, si. Le script compile la
bibliothèque avec `--emit asm`, puis
[`asm.py`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/iterateurs/asm.py)
extrait les deux fonctions, retire les directives, et les compare :

```text
-- cargo rustc --release --lib -- --emit asm
-- ca_boucle : 49 instructions · ca_iterateurs : 49 instructions
-- instructions présentes d'un seul côté : 3 et 3
   je L                               | jne L
   cmpb $1, -12(%r9)                  | cmpb $0, -12(%r9)
   cmpb $0, 9(%rcx)                   | cmpb $0, 9(%rdi,%rcx,4)
```

Le cœur de la boucle, côte à côte :

```text
   L10:                               | L5:
   cmpb %dl, -13(%r9)                 | cmpb %dl, -13(%r9)
   jne L12                            | jne L8
   cmpb $1, -12(%r9)                  | cmpb $0, -12(%r9)
   je L12                             | jne L8
   movl -21(%r9), %r10d               | movl -21(%r9), %r10d
   movl -17(%r9), %r11d               | movl -17(%r9), %r11d
   imulq %r10, %r11                   | imulq %r10, %r11
   addq %r11, %rax                    | addq %r11, %rax
   L12:                               | L8:
   cmpb %dl, -1(%r9)                  | cmpb %dl, -1(%r9)
   jne L15                            | jne L11
   cmpb $0, (%r9)                     | cmpb $0, (%r9)
   jne L15                            | jne L11
```

- **Même nombre d'instructions, mêmes opérations.** Les trois différences
  sont des formulations équivalentes : « sauter si remboursée vaut 1 » contre
  « sauter si remboursée ne vaut pas 0 », ou une adresse calculée en une
  instruction au lieu de deux.
- **Aucun appel** : `filter`, `map`, `sum` et les deux fermetures ont été
  intégrés et ont disparu. Il ne reste que la boucle.
- **Aucune vérification de borne** dans la version en boucle non plus :
  `ventes[i]` devrait vérifier que `i < len`, mais le compilateur a prouvé
  que la condition du `while` le garantit déjà.
- Les deux versions traitent **deux ventes par tour** (`addq $2, %rcx`,
  et les ventes sont à 12 octets d'écart : `-13(%r9)` puis `-1(%r9)`) : le
  compilateur a déroulé les deux boucles de la même façon.

C'est ce que Rust appelle une **abstraction à coût nul** : ce que l'on
n'utilise pas, on ne le paie pas, et ce que l'on utilise, on n'aurait pas pu
l'écrire mieux à la main. La chaîne d'itérateurs n'est pas plus rapide que la
boucle ; elle n'est pas plus lente, et elle dit ce qu'elle fait.

> [!NOTE]
> Ce résultat suppose `--release`. En mode debug, sans optimisation, chaque
> adaptateur reste un vrai appel de fonction, et la chaîne d'itérateurs est
> plusieurs fois plus lente que la boucle. C'est une raison de ne jamais
> mesurer en debug (chapitre I.6).

Les itérateurs ont même un avantage, que cet exemple ne montre pas : un
`for` sur `iter()` ne vérifie jamais les bornes, là où une boucle avec index
dépend de l'optimiseur pour les retirer. Quand l'index est calculé de façon
moins évidente (`ventes[i * 2 + 1]`), la vérification reste.

## Ce qu'il faut retenir du chapitre

- **Une fermeture capture son environnement** : par `&` (`Fn`), par
  `&mut` (`FnMut`) ou par valeur (`FnOnce`), selon ce qu'elle en fait. Ce
  sont les règles d'emprunt (E0507).
- **`move` emporte les variables** : nécessaire pour rendre une fermeture
  ou l'envoyer à un thread.
- **Une fermeture est une structure anonyme** de la taille de ce qu'elle
  capture : 4 octets pour un taux, rien sur le tas.
- **Les itérateurs sont paresseux** : rien ne se passe avant un
  consommateur, et le calcul s'arrête dès qu'il a ce qu'il veut.
- **Boucle et chaîne d'itérateurs donnent le même code machine** : 49
  instructions chacune, 3 formulées autrement, aucun appel, même temps.
- **Mesurer en release** : en debug, les abstractions coûtent.
