---
title: "V.6.1 Mots de passe et secrets"
weight: 1
---

# V.6.1 Mots de passe et secrets

## Une empreinte doit être lente

On ne stocke jamais un mot de passe, mais son **empreinte** : à la
connexion, on recalcule l'empreinte du mot de passe saisi et on compare. Le
jour où la base fuit, l'attaquant a les empreintes, et essaie des millions
de mots de passe probables jusqu'à retrouver les mêmes. Tout se joue donc
sur une question : combien d'essais par seconde ?
([`src/bin/mots_de_passe.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/securite/src/bin/mots_de_passe.rs)). Sortie du
script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. mots de passe et secrets
-- cargo run --release --bin mots_de_passe
-- combien d'essais par seconde, sur un cœur ?
   SHA-256                           2569369 essais/s
   Argon2id 19 Mio, 2 passes            45.6 essais/s  (22 ms par empreinte)
   un dictionnaire de 10 millions de mots : 4 s en SHA-256, 2.5 jours en Argon2id
   Argon2id 64 Mio, 3 passes             7.4 essais/s  (135 ms par empreinte)
```

SHA-256 est une excellente fonction de hachage, conçue pour être
**rapide** : c'est exactement ce qu'il ne faut pas ici. Sur une carte
graphique, un attaquant en calcule des milliards par seconde. **Argon2id**,
vainqueur de la Password Hashing Competition (2015) et recommandé par
l'OWASP, est lent **exprès**, et gourmand en mémoire : 19 Mio par calcul
avec les paramètres par défaut, ce qui limite le nombre de calculs
parallèles sur une carte graphique. Le serveur paie 22 ms à chaque
connexion, une fois ; l'attaquant les paie à chaque essai.

Les paramètres se règlent selon le matériel : on vise quelques dizaines de
millisecondes par connexion. Le format de l'empreinte les enregistre, ce
qui permet de les augmenter plus tard : une empreinte ancienne se vérifie
avec ses propres paramètres, et se recalcule avec les nouveaux à la
connexion suivante.

## Le format PHC

```text
-- une empreinte Argon2id (format PHC)
   $argon2id$v=19$m=19456,t=2,p=1$<sel : 22 caractères>$<empreinte : 43 caractères>
   le même mot de passe deux fois, deux empreintes identiques ? false
   vérifier "moulin-2026" : true
   vérifier "moulin-2025" : false
```

La chaîne contient tout : l'algorithme, sa version, ses paramètres, le
**sel** et l'empreinte. Le sel est tiré au hasard pour chaque empreinte :
deux clients qui ont le même mot de passe ont des empreintes différentes, et
l'attaquant doit attaquer chaque compte séparément, sans table précalculée.

```rust
    let argon = Argon2::default();
    let a = argon.hash_password(b"moulin-2026").unwrap().to_string();
```

La vérification compare en **temps constant** : une comparaison qui
s'arrête au premier octet différent révélerait, par sa durée, combien
d'octets sont justes.

## Des secrets qui ne s'affichent pas

Une clé d'API, un mot de passe de base de données : ces valeurs finissent
souvent dans un journal, par un `{:?}` sur une structure de configuration.
Le chapitre III.7 a écrit son propre `Secret<T>` ; la crate `secrecy` en
fournit un :

```text
-- un secret qui ne s'affiche pas
   {:?} : SecretBox<str>([REDACTED])
   longueur, sans l'afficher : 18
```

Pour lire la valeur, il faut appeler `expose_secret()` : un nom qui se
voit en revue de code. `SecretBox` efface aussi la mémoire à la
destruction (crate `zeroize`), pour que le secret ne traîne pas dans un
fichier d'image mémoire. Les secrets eux-mêmes viennent de variables
d'environnement ou d'un coffre (Vault, le gestionnaire de secrets du
fournisseur de nuage), jamais du dépôt git.
