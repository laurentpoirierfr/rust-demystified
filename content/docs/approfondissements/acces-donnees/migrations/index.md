---
title: "V.4.2 Les migrations"
weight: 2
---

# V.4.2 Les migrations

## Des fichiers numérotés, appliqués une fois

Une **migration** est un fichier SQL qui fait passer le schéma d'une
version à la suivante. Elles sont rangées dans un dossier, préfixées par
leur version (ici une date), et appliquées dans l'ordre, **une seule fois**
chacune ([`migrations/`](https://github.com/laurentpoirierfr/rust-demystified/tree/main/exemples/acces-donnees/migrations)) :

```sql
-- Une description, facultative : les produits existants n'en ont pas.
alter table produit add column description text;
```

`sqlx::migrate!()` lit le dossier **à la compilation** et inclut les
migrations dans le binaire : le programme déployé porte le schéma qu'il
attend, et l'applique au démarrage
([`src/bin/catalogue.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/acces-donnees/src/bin/catalogue.rs)). Sortie du script
[`demo.sh`](../verifiees/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 2. les migrations
-- catalogue, sur une base vierge (migrations incluses par sqlx::migrate!)
-- migrations intégrées au binaire
   20261201000001 produit
   20261201000002 commande
   20261201000003 description
   appliquées : 3 (table _sqlx_migrations)
   relancées : aucune nouvelle, aucune erreur
```

La table `_sqlx_migrations` garde la version, la description, la date et
une **somme de contrôle** de chaque migration appliquée. Relancer ne fait
rien : chaque instance d'un service peut appliquer les migrations au
démarrage sans risque, sqlx prend un verrou consultatif PostgreSQL pour
qu'une seule le fasse à la fois.

```text
-- des requêtes vérifiées à la compilation
   Some(Produit { id: 1, reference: "CAF-0042", nom: "Moulin à café", prix_centimes: 3490, stock: 2, description: None })
   None
   commande de alice, 1 × CAF-0042 : Some(1)
   commande de bruno, 2 × CAF-0042 : None
   commande de chloé, 10 × FIL-0007 : Some(2)
```

Bruno demande deux moulins quand il n'en reste qu'un : `commander` ne
trouve pas de ligne à mettre à jour (`where stock >= $2`), sort sans
`commit`, et la transaction est annulée. Aucune commande n'a été créée :
celle de Chloé prend le numéro 2.

## Ce que l'outil refuse

Un second programme lit les migrations **à l'exécution**, pour pouvoir les
modifier pendant la démonstration
([`src/bin/migrer.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/acces-donnees/src/bin/migrer.rs)). Une nouvelle migration
s'ajoute aux autres :

```text
-- une nouvelle migration : 20261201000004_index_nom.sql
   ok
…
   appliquée : 20261201000004 index nom
```

Une migration déjà appliquée, modifiée d'un mot dans un commentaire :

```text
-- on corrige une faute dans un commentaire de 20261201000002_commande.sql
   erreur : migration 20261201000002 was previously applied but has been modified
```

La somme de contrôle a changé. sqlx refuse, parce que la base de production
a reçu l'ancienne version : les deux schémas pourraient diverger sans que
personne ne le voie. **Une migration publiée ne se modifie plus** ; on en
écrit une nouvelle.

Une migration qui échoue : rendre `description` obligatoire, alors qu'un
produit n'en a pas.

```text
-- une migration qui échoue : 20261201000005_description_obligatoire.sql
   erreur : while executing migration 20261201000005: error returned from database: column "description" of relation "produit" contains null values at line …
…
-- le schéma après l'échec : description est-elle encore facultative ?
   description : nullable = YES
```

Chaque migration s'exécute dans une transaction, et PostgreSQL sait annuler
un changement de schéma (le DDL y est transactionnel, ce qui n'est pas le
cas de MySQL). La migration ratée n'a rien laissé, et n'est pas enregistrée.

## Changer le schéma sans arrêter le service

Pendant un déploiement progressif, l'ancienne et la nouvelle version du
service tournent en même temps sur la même base. Renommer `nom` en
`libelle` d'un coup casse l'ancienne version. On procède en plusieurs
déploiements, selon le motif **étendre puis contracter** :

1. **étendre** : ajouter `libelle`, nullable ; le code écrit les deux
   colonnes, lit l'ancienne ;
2. **recopier** : une migration remplit `libelle` pour les lignes
   existantes ; le code lit la nouvelle colonne ;
3. **contracter** : une fois l'ancienne version retirée, rendre `libelle`
   obligatoire et supprimer `nom`.

Chaque étape est une migration et une version du code compatibles avec
l'étape précédente. Les requêtes vérifiées aident : à chaque étape, le
compilateur dit quelles requêtes utilisent encore l'ancienne colonne.
