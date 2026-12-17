---
title: "III.3.3 Fuseaux et heure d'été"
weight: 3
---

# III.3.3 Fuseaux et heure d'été

## Un instant, trois horloges

Un `Timestamp` est un instant, le même partout. Le convertir dans un fuseau
donne l'heure qu'affichent les horloges de ce lieu
([`src/bin/fuseaux.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/temps/src/bin/fuseaux.rs)).
Sortie du script [`demo.sh`](../horloges/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. fuseaux et heure d'été
-- cargo run --release --bin fuseaux
-- un même instant : 2026-05-12T07:15:00Z
   Europe/Paris      2026-05-12 09:15 CEST (UTC+02:00)
   America/Montreal  2026-05-12 03:15 EDT (UTC-04:00)
   Asia/Tokyo        2026-05-12 16:15 JST (UTC+09:00)
```

Un fuseau est un **nom** (`Europe/Paris`), pas un décalage (`+02:00`) :
le décalage de Paris est +01:00 l'hiver et +02:00 l'été, et ses règles ont
changé plusieurs fois au cours du siècle. `jiff` lit la base des fuseaux de
l'IANA installée sur le système. La règle de stockage : un `Timestamp` en
UTC, plus le nom du fuseau si l'heure locale compte (une heure de rendez-vous,
une heure limite).

## L'heure qui n'existe pas

Le dimanche 29 mars 2026, à 2 h du matin, les horloges françaises passent à
3 h. 2 h 30 n'existe pas :

```text
-- passage à l'heure d'été : dimanche 29 mars 2026, 2 h → 3 h
   2 h 30 : Gap { before: 01:00:00, after: 02:00:00 }
   to_zoned(2 h 30) = 2026-03-29T03:30:00+02:00[Europe/Paris]
   en mode strict : Err("error converting datetime to instant in time zone Europe/Paris: datetime is ambiguous since it falls into a gap between offsets +01 and +02")
```

`jiff` le dit (`Gap`, un trou entre deux décalages), et laisse choisir :
`to_zoned` applique la règle compatible avec les autres systèmes (avancer
de la taille du trou : 3 h 30), `unambiguous` refuse. Une tâche planifiée
« tous les jours à 2 h 30 » doit choisir l'un ou l'autre ; ne pas choisir,
c'est ne pas s'exécuter ce jour-là, ou deux fois en octobre.

## L'heure qui existe deux fois

Le dimanche 25 octobre 2026, à 3 h, les horloges reviennent à 2 h. 2 h 30
a lieu deux fois, à une heure d'intervalle :

```text
-- retour à l'heure d'hiver : dimanche 25 octobre 2026, 3 h → 2 h
   2 h 30 : Fold { before: 02:00:00, after: 01:00:00 }
   première : 2026-10-25T02:30:00+02:00[Europe/Paris]
   seconde  : 2026-10-25T02:30:00+01:00[Europe/Paris]
```

Une date et une heure locales ne désignent pas toujours un instant unique.
C'est la raison de stocker les instants en UTC : l'horodatage d'une
commande passée à 2 h 30 cette nuit-là doit dire laquelle des deux.

## Un jour de 23 heures

Une commande est passée le samedi 28 mars à 10 h. Que vaut « un jour plus
tard » ?

```text
-- une commande la veille du changement d'heure, samedi 28 mars 2026 à 10 h
   + 1 jour   = 2026-03-29T10:00:00+02:00[Europe/Paris]
   + 24 h     = 2026-03-29T11:00:00+02:00[Europe/Paris]
   durée réelle du dimanche 29 mars : 23h
```

`jiff` distingue les unités du **calendrier** (jours, mois) et les unités
**physiques** (heures, secondes). Ajouter un jour donne la même heure le
lendemain ; ajouter 24 heures donne 11 h, car ce dimanche ne dure que 23
heures. Ni l'un ni l'autre n'est faux : « livré demain à la même heure » et
« le lien expire dans 24 heures » sont deux règles différentes, et le code
doit dire laquelle il applique. Avec une simple addition de secondes à un
horodatage, la première est impossible à écrire juste.

## Ce qu'il faut retenir du chapitre

- **`Instant` pour mesurer** (monotone), **`SystemTime` pour dater**
  (peut reculer, d'où un `Result`) ; ils ne se mélangent pas (E0308).
- **`Duration` porte son unité** et ne peut pas être négative.
- **La bibliothèque standard n'a pas de calendrier** : `jiff` (ou `chrono`)
  pour les dates, les fuseaux et l'heure d'été.
- **Une date civile n'est pas un instant** : un férié est une `Date`, une
  commande un `Zoned` ; l'heure limite se juge à l'heure de l'entrepôt.
- **Stocker en UTC**, et le nom du fuseau quand l'heure locale compte.
- **L'heure d'été crée des heures qui n'existent pas** (`Gap`) **ou qui
  existent deux fois** (`Fold`), et des jours de 23 ou 25 heures : un jour
  n'est pas 24 heures.
