---
title: "V.12.3 Au moins une fois, donc idempotent"
weight: 3
---

# V.12.3 Au moins une fois, donc idempotent

## Le message relivré

Une livraison **exactement une fois** n'existe pas entre deux systèmes :
entre le traitement d'un message et son acquittement, il y a toujours un
instant où une panne fait perdre l'un ou l'autre. On choisit donc **au
moins une fois**, et le consommateur doit supporter les doublons. Le
programme [`idempotence`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evenementiel/src/bin/idempotence.rs) simule la panne : le
service de stock réserve, puis s'arrête avant d'acquitter. Sortie du
script [`demo.sh`](../nats/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- consommateur naïf, stock initial 500
   livraison 1 de commande-1003-reserver : 10 réservés, stock 490
   … le service s'arrête avant d'acquitter ; JetStream relivre après 500 ms
   livraison 2 de commande-1003-reserver : 10 réservés, stock 480
   stock final : 480 (attendu : 490)
```

Vingt filtres réservés pour une commande de dix. Aucune erreur, aucun
message dans les journaux ; on le découvrira à l'inventaire.

## Un consommateur idempotent

Un traitement **idempotent** donne le même résultat qu'on l'applique une
ou plusieurs fois. Le moyen le plus sûr : enregistrer l'identifiant de
chaque événement traité, **dans la même transaction** que son effet :

```rust
    disponible: u32,
    traites: HashSet<String>,
```

```rust
        if idempotent && !base.traites.insert(id.clone()) {
```

```text
-- consommateur idempotent, stock initial 500
   livraison 1 de commande-1003-reserver : 10 réservés, stock 490
   … le service s'arrête avant d'acquitter ; JetStream relivre après 500 ms
   livraison 2 de commande-1003-reserver : déjà traité, ignoré
   stock final : 490 (attendu : 490)
```

Dans un vrai service, `traites` est une table, avec l'identifiant de
l'événement comme clé primaire. La réservation et l'insertion de
l'identifiant se font dans la même transaction PostgreSQL : soit les deux
ont eu lieu, et la seconde livraison bute sur la clé, soit aucun, et la
seconde livraison fait le travail. Les deux séparés, on retrouverait le
problème : une panne entre les deux.

L'identifiant vient de l'**événement**, pas du message : ici, l'en-tête
`Nats-Msg-Id`, posé par l'émetteur et stable d'une tentative à l'autre.
Le numéro de séquence de JetStream ne suffit pas : si l'émetteur a publié
deux fois sans identifiant, les deux copies ont deux séquences.

## D'autres façons d'être idempotent

Certains traitements le sont naturellement :

- **une affectation** plutôt qu'un calcul : « le statut est expédiée »
  supporte d'être appliqué deux fois, « retirer 10 du stock » non ;
- **une version** : « passer de la version 4 à la version 5 », refusé si
  la version n'est plus 4 (un verrou optimiste) ;
- **une clé naturelle** : insérer le paiement de la commande 1003, avec
  une contrainte d'unicité sur le numéro de commande.

Quand aucun ne s'applique, la table des événements traités fonctionne
toujours. Elle se purge des identifiants plus vieux que la durée de
rétention du flux.

## Ce qu'il faut retenir du chapitre

- **Des événements plutôt que des appels** : chaque service publie ce qui
  lui arrive, sans connaître ceux qui réagissent.
- **NATS de base** livre au plus une fois, aux présents ; **JetStream**
  garde les messages, et un consommateur durable reprend où il en était.
- **Acquitter après le traitement** : sans acquittement, le message est
  relivré. C'est la livraison au moins une fois.
- **Une saga remplace la transaction** : des étapes locales, chacune avec
  sa compensation ; le stock réservé est rendu si le paiement échoue.
- **Chorégraphie** pour une saga courte, **orchestration** quand elle
  s'allonge ; le motif **outbox** pour publier et écrire en base ensemble.
- **Idempotence obligatoire** : un consommateur naïf réserve 20 filtres
  pour 10 ; il enregistre les identifiants traités dans la même
  transaction que leur effet.
