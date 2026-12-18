---
title: "V.14.3 L'opérateur"
weight: 3
---

# V.14.3 L'opérateur

## La boucle de réconciliation

Un opérateur ne réagit pas à des commandes (« crée », « agrandis »). Il
compare l'**état voulu** (la vitrine) à l'**état réel** (le Deployment),
et corrige l'écart. Sa fonction de **réconciliation** est appelée à chaque
changement, pour une vitrine donnée, et doit pouvoir l'être autant de fois
qu'on veut : elle décrit ce qui doit exister, elle ne compte pas ce qui a
été fait ([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/kubernetes/src/lib.rs)) :

```rust
pub async fn reconcilier(v: Arc<Vitrine>, ctx: Arc<Contexte>) -> Result<Action, kube::Error> {
    ctx.reconciliations.fetch_add(1, Ordering::Relaxed);
    let espace = v.namespace().unwrap();
    let deploiements: Api<Deployment> = Api::namespaced(ctx.client.clone(), &espace);
    let applique = PatchParams::apply(GESTIONNAIRE).force();
    let d = deploiements
        .patch(&v.name_any(), &applique, &Patch::Apply(deploiement(&v)))
        .await?;
    let pretes = d.status.and_then(|s| s.ready_replicas).unwrap_or(0);
```

Elle applique le Deployment complet, côté serveur et en force, puis
recopie le nombre de pods prêts dans le statut de la vitrine. Pas de
« si le Deployment n'existe pas, le créer, sinon le modifier » : une seule
écriture, idempotente, comme le consommateur du chapitre V.12.

Le **contrôleur** de kube-rs appelle cette fonction. Il surveille les
vitrines, et les Deployments qu'elles possèdent : un changement sur l'un
d'eux déclenche la réconciliation de sa vitrine
([`src/bin/operateur.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/kubernetes/src/bin/operateur.rs)) :

```rust
    let operateur = Controller::new(vitrines.clone(), watcher::Config::default())
        .owns(deploiements.clone(), watcher::Config::default())
        .run(reconcilier, erreur, ctx.clone())
        .for_each(|_| async {});
```

## Ce que l'opérateur répare

L'opérateur tourne dans une tâche, pendant qu'un scénario modifie la
vitrine et casse ce qu'il a créé. Sortie du script
[`demo.sh`](../client/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- kubectl apply : une vitrine de 2 répliques
   [   4 s] Deployment créé, statut de la vitrine : 2 prêtes
-- la vitrine passe à 3 répliques
   [   5 s] statut : 3 prêtes
```

Les pods de l'image vide démarrent en un instant, et la sonde de
disponibilité (`/sante`, interrogée chaque seconde) les déclare prêts
aussitôt. Ensuite, deux pannes humaines :

```text
-- quelqu'un ramène le Deployment à 1 réplique, à la main
   réponse du serveur : replicas Some(1)
   [   5 s] l'opérateur a remis 3 répliques
-- quelqu'un supprime le Deployment
   [   5 s] l'opérateur l'a recréé (nouvel uid)
   [   6 s] statut : 3 prêtes
```

La modification à la main est annulée en moins d'une seconde : le
Deployment a changé, l'opérateur est réveillé, et réapplique l'état voulu.
La vitrine est la **source de vérité** ; le Deployment n'en est qu'une
conséquence. Un `kubectl scale` sur un objet géré par un opérateur ne
tient pas : c'est voulu, et c'est souvent une surprise.

## Le ramasse-miettes

```text
-- kubectl delete vitrine
   [  21 s] Deployment supprimé par le ramasse-miettes (ownerReferences)
-- 26 réconciliations en tout
```

L'opérateur n'a rien fait pour supprimer le Deployment : il avait déclaré
la vitrine comme **propriétaire** :

```rust
            owner_references: Some(vec![v.controller_owner_ref(&()).unwrap()]),
```

Le ramasse-miettes de Kubernetes supprime les objets dont le propriétaire
a disparu, puis les ReplicaSets et les pods, en cascade. Le délai varie :
quelques instants lors d'un premier essai, 15 secondes dans ce passage, le
temps que le ramasse-miettes d'un cluster neuf remarque la disparition. Il
n'est pas garanti ; ce qui l'est, c'est que la suppression aura lieu.
Quand il faut agir **avant** la suppression (vider un cache, prévenir un
service externe), l'opérateur pose un **finaliseur**, que kube-rs gère
avec `finalizer()`.

Les 26 réconciliations pour cinq changements : chaque écriture de
l'opérateur, chaque pod devenu prêt, réveille la boucle. C'est sans
danger, puisque la réconciliation est idempotente, mais c'est la raison
de la garder rapide, et de ne pas y appeler un service lent.

## Ce qu'il faut retenir du chapitre

- **Kubernetes est une API** d'états voulus ; kube-rs en est un client
  typé, qui marche sur un poste et dans un pod.
- **Concurrence optimiste** : une écriture fondée sur une version périmée
  est refusée (409).
- **Application côté serveur** : on envoie les champs qu'on possède, sous
  un nom de gestionnaire ; les conflits sont nommés.
- **Une CRD se génère depuis un type Rust**, et le serveur d'API applique
  ses règles à tous les clients : 50 répliques refusées avant d'exister.
- **Un opérateur réconcilie** : il décrit l'état voulu, idempotent, à
  chaque changement ; une modification à la main est annulée.
- **ownerReferences** : supprimer la vitrine supprime ce qu'elle possède ;
  un finaliseur pour agir avant.
