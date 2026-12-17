---
title: "III.2.2 Écrire"
weight: 2
---

# III.2.2 Écrire

## Sans tampon, chaque morceau est un appel système

Un `File` implémente `Write` sans tampon : chaque écriture est transmise au
système d'exploitation. Écrire un million de lignes directement
([`src/bin/ecrire.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/fichiers/src/bin/ecrire.rs)) :

```rust
    if mode == "direct" {
        let mut sortie = fichier;
        for i in 0..1_000_000 {
            writeln!(sortie, "REF-{i:07};Produit n°{i};{}", 100 + i * 7 % 9900).unwrap();
        }
```

L'autre version enveloppe le fichier dans un `BufWriter`, qui accumule les
écritures dans un tampon de 8 Kio et ne le transmet que plein. Deux
exécutions de chaque. Sortie du script [`demo.sh`](../lire/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. écrire
-- cargo run --release --bin ecrire -- ~/tmp/sortie.csv direct
   direct  34797890 octets ·  2428 ms
-- cargo run --release --bin ecrire -- ~/tmp/sortie.csv tampon
   tampon  34797890 octets ·    83 ms
-- cargo run --release --bin ecrire -- ~/tmp/sortie.csv direct
   direct  34797890 octets ·  2425 ms
-- cargo run --release --bin ecrire -- ~/tmp/sortie.csv tampon
   tampon  34797890 octets ·    81 ms
-- appels système write sur le fichier (strace)
   direct   8111110 appels write
   tampon      4249 appels write
```

Trente fois plus lent sans tampon. Et le compte des appels réserve une
surprise : pas un million, mais **huit millions**. `writeln!` n'assemble
pas la ligne avant de l'écrire ; il transmet chaque morceau dans l'ordre :
`"REF-"`, la référence, `";Produit n°"`, le numéro, `";"`, le prix, la fin de
ligne. Sans tampon, chaque morceau devient un appel système.

C'est le piège le plus courant des programmes Rust qui écrivent « lentement
sans raison ». `println!` y échappe en partie : la sortie standard a son
propre tampon, vidé à chaque fin de ligne. Pour beaucoup de lignes vers la
sortie standard, `io::stdout().lock()` dans un `BufWriter`.

## `flush` et les erreurs perdues

Un `BufWriter` écrit son reste quand il est détruit. Mais `Drop` ne peut
pas rendre d'erreur : si le disque est plein au dernier bloc, l'erreur est
**ignorée en silence**. D'où le `flush()` explicite à la fin, dont on
vérifie le résultat
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/fichiers/src/lib.rs)) :

```rust
pub fn ecrire_catalogue(chemin: &Path, n: usize) -> io::Result<()> {
    let mut sortie = BufWriter::new(File::create(chemin)?);
    writeln!(sortie, "reference;libelle;centimes")?;
    for i in 0..n {
        writeln!(sortie, "REF-{i:07};Produit n°{i};{}", 100 + i * 7 % 9900)?;
    }
    sortie.flush()
}
```

Même `flush` ne garantit pas que les données sont sur le disque : elles
sont dans le cache du système. Pour un fichier qui doit survivre à une
coupure de courant (un journal de commandes), `File::sync_all()`. Et pour
ne jamais laisser un catalogue à moitié écrit, on écrit dans un fichier
temporaire du même dossier, puis on le renomme (`fs::rename`), ce qui est
atomique.
