---
title: "V.16.1 Un modèle de langage"
weight: 1
---

# V.16.1 Un modèle de langage

## Des fichiers et des multiplications

Un modèle de langage est une fonction : il reçoit une suite de **jetons**
(des morceaux de mots, numérotés), et rend, pour chacun des 151 000 jetons
de son vocabulaire, la probabilité d'être le suivant. On en choisit un, on
l'ajoute, et on recommence. Tout le reste (répondre, résumer, traduire)
vient de cette boucle.

La crate **candle** exécute ces modèles en Rust pur : tenseurs, opérations
sur le processeur ou la carte graphique, et les architectures courantes
déjà écrites. Le modèle est **Qwen2.5-0.5B-Instruct** : 0,5 milliard de
paramètres, public, téléchargé une fois (988 Mo) et gardé dans le cache
local ([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/ia/src/lib.rs)). Sortie du script
[`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- Qwen/Qwen2.5-0.5B-Instruct chargé en 1.6 s (poids en f32 sur le processeur)
-- le texte devient des jetons
   Moulin à café manuel   7 jetons : «M» «ou» «lin» « à» « café» « man» «uel»
   Coffee grinder         2 jetons : «Coffee» « grinder»
   CAF-0042               6 jetons : «CAF» «-» «0» «0» «4» «2»
```

Le découpage a été appris sur des textes surtout anglais : « Coffee
grinder » tient en 2 jetons, « Moulin à café manuel » en 7. Le français
coûte plus cher, et les tarifs des API de modèles se comptent en jetons.
Une référence produit est découpée chiffre par chiffre : pour le modèle,
`CAF-0042` n'est pas un identifiant, c'est une suite de symboles.

## La boucle de génération

```rust
        while produits.len() < max {
            // Le premier passage lit toute l'invite ; les suivants, le seul
            // dernier jeton : le reste est dans le cache des clés et valeurs.
            let nouveaux = &contexte[position..];
            let entree = Tensor::new(nouveaux, &self.appareil)?.unsqueeze(0)?;
```

```rust
            position = contexte.len();
            let jeton = choix.sample(&logits)?;
```

Le premier passage lit les 56 jetons de l'invite d'un coup ; ensuite,
chaque passage n'ajoute qu'un jeton, grâce au **cache des clés et
valeurs** qui garde le calcul des précédents :

```text
-- génération gloutonne (toujours le jeton le plus probable)
   passage 1 : "Un moulin à café manuel en bois, une pièce de cuisine à la fois chic et pratique."
   passage 2 : "Un moulin à café manuel en bois, une pièce de cuisine à la fois chic et pratique."
   56 jetons lus, 22 produits, premier jeton en 393 ms, 6 jetons par seconde ensuite
```

6 jetons par seconde, c'est lent, et ce n'est pas le calcul : chaque jeton
relit les 2 Go de poids (0,5 milliard de nombres de 4 octets), soit 12 Go
par seconde, à peu près ce que la mémoire de ce portable débite en
pratique. La génération est
limitée par la **bande passante mémoire**. D'où les poids réduits à 16, 8
ou 4 bits (la **quantification**), et les cartes graphiques, dont la
mémoire est dix fois plus rapide.

## Le tirage

Choisir toujours le jeton le plus probable donne une réponse
reproductible, souvent plate. Les assistants **tirent au sort** parmi les
probables, avec une **température** qui aplatit ou accentue les écarts :

```text
-- tirage à température 0,8, graines 1 et 2
   graine 1 : "Trouvez votre granddeste écrin caoutchouc pour un café manuel en bois à l'avantage du soleil."
   graine 2 : "Un moulin à café manuel en bois est la pierre d'une armure du temps."
```

Avec une graine fixée, le tirage est reproductible aussi ; sans graine, la
même question donne des réponses différentes à chaque fois. Un petit
modèle tiré au sort dérape vite (« granddeste écrin caoutchouc ») : pour
un usage qui doit être fiable, température basse, ou nulle.

## Ce que le modèle ne sait pas

```text
-- ce que le modèle ne peut pas savoir
   Le moulin à café CAF-0042 est vendu à environ 150€. Il reste en stock.
   (catalogue : 3490 centimes, 4 en stock)
```

Le modèle n'a jamais vu le catalogue : il produit la suite **plausible**
d'une question sur un prix, avec la même assurance que pour une phrase
d'accroche. Ce n'est pas un défaut de ce petit modèle, c'est la nature de
la boucle : un modèle cent fois plus grand inventerait un prix plus
vraisemblable, pas le vrai. Le prix du moulin doit venir de la base de la
boutique. La page suivante cherche dans le catalogue ; la dernière donne
au modèle les moyens de le consulter.
