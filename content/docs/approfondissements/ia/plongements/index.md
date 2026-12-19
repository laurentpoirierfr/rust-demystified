---
title: "V.16.2 Chercher par le sens"
weight: 2
---

# V.16.2 Chercher par le sens

## Un texte, un vecteur

Un client tape « de quoi moudre mon café le matin ». Le moulin s'appelle
« Moulin à café manuel » : une recherche par mots ne trouve rien qui
contienne « moudre ». Un modèle de **plongements** (embeddings)
transforme un texte en un vecteur de quelques centaines de nombres, tel
que deux textes de sens voisin donnent des vecteurs voisins. On plonge
chaque fiche produit une fois, la question à chaque recherche, et on trie
par **similarité cosinus** ([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/ia/src/lib.rs)) :

```rust
        let sortie = self.modele.forward(&entree, &types, None)?; // [1, jetons, 384]
        let moyenne = sortie.mean(1)?.squeeze(0)?;
        let norme = moyenne.sqr()?.sum_all()?.sqrt()?;
        Ok(moyenne.broadcast_div(&norme)?.to_vec1()?)
```

Le modèle (de la famille BERT) rend un vecteur par jeton ; leur moyenne
représente le texte, ramenée à une longueur de 1 pour que le produit
scalaire de deux vecteurs soit leur cosinus. Le modèle est
**multilingual-e5**, public, en trois tailles.

## Une évaluation, pas une impression

Six questions de clients, et pour chacune le produit qu'un vendeur aurait
proposé ([`src/bin/rechercher.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/ia/src/bin/rechercher.rs)). Sortie
du script [`demo.sh`](../modele/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- recherche par mots : 1 produits attendus sur 6 trouvés
-- intfloat/multilingual-e5-small : 384 nombres, chargé en 1.1 s, 12 produits plongés en 828 ms
   de quoi moudre mon café le matin                     → 0.863 Moulin à café manuel       ✓
   un cadeau pour quelqu'un qui aime le thé             → 0.834 Café en grains d'Éthiopie  ✗ attendu THE-0007 au rang 4
   pour cultiver des herbes aromatiques sur mon balcon  → 0.860 Arrosoir en zinc           ✗ attendu JAR-0084 au rang 2
   se tenir au chaud sur le canapé                      → 0.828 Balance de cuisine         ✗ attendu MAI-0247 au rang 11
   peser la farine pour un gâteau                       → 0.810 Balance de cuisine         ✓
   préparer un café filtre sans machine                 → 0.872 Cafetière à piston         ✓
   produit attendu en tête : 3 sur 6
```

Le moulin, la balance et la cafetière à piston sont trouvés sans un mot en
commun avec la question. Les erreurs sont proches (l'arrosoir avant les
graines de basilic, pour le balcon), sauf une : le plaid en laine, pour
« se tenir au chaud », est onzième sur douze.

Le modèle moyen, deux fois plus gros, trouve moins :

```text
   produit attendu en tête : 2 sur 6
```

Le grand, six fois plus gros que le petit :

```text
-- intfloat/multilingual-e5-large : 1024 nombres, chargé en 1.5 s, 12 produits plongés en 3522 ms
   de quoi moudre mon café le matin                     → 0.849 Moulin à café manuel       ✓
   un cadeau pour quelqu'un qui aime le thé             → 0.850 Théière en fonte           ✓
   pour cultiver des herbes aromatiques sur mon balcon  → 0.862 Arrosoir en zinc           ✗ attendu JAR-0084 au rang 2
   se tenir au chaud sur le canapé                      → 0.828 Balance de cuisine         ✗ attendu MAI-0247 au rang 6
   peser la farine pour un gâteau                       → 0.860 Balance de cuisine         ✓
   préparer un café filtre sans machine                 → 0.864 Cafetière à piston         ✓
   produit attendu en tête : 4 sur 6
```

Trois enseignements, qu'aucune démonstration choisie pour bien tomber
n'aurait donnés :

- **Plus grand n'est pas toujours mieux** : le modèle moyen (base) fait
  moins bien que le petit sur ces questions ; le grand fait mieux, pour
  quatre fois le temps de calcul. Seule une évaluation sur ses propres
  questions le dit.
- **Les scores ne sont pas des probabilités** : tout est entre 0,81 et
  0,89. Un seuil « pertinent au-dessus de 0,85 » n'a pas de sens ; seul
  l'ordre compte.
- **Le texte compte plus que le modèle** : la fiche du plaid dit « Laine
  mérinos, 130 × 170 cm, gris chiné », et rien sur la chaleur ou le
  canapé. Aucun modèle ne la trouve. Une description écrite pour les
  clients améliore la recherche plus qu'un modèle plus gros.

## En production

Les vecteurs des produits se calculent à l'écriture de la fiche, et se
rangent dans la base : PostgreSQL avec l'extension pgvector, un index
HNSW, et la recherche devient un `ORDER BY` sur la distance. On combine
souvent les deux recherches (**recherche hybride**) : les mots pour les
références et les noms exacts, les plongements pour les intentions. Et
le jeu de questions de cette page devient un test, relancé à chaque
changement de modèle ou de fiches.
