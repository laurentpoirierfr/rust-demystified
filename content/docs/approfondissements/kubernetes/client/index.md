---
title: "V.14.1 Le client"
weight: 1
---

# V.14.1 Le client

## Un client de l'API

Tout Kubernetes est une API REST : nœuds, pods, Deployments, ConfigMaps
sont des **ressources**, qu'on lit, crée, modifie et surveille. kubectl
n'est qu'un client parmi d'autres. Avec kube, chaque type de ressource
est un type Rust (crate `k8s-openapi`), et `Api<T>` porte les
opérations ([`src/bin/client.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/kubernetes/src/bin/client.rs)) :

```rust
    let client = Client::try_default().await?;
```

`try_default` lit le fichier `KUBECONFIG` sur un poste de travail, ou
le jeton du compte de service quand le programme tourne dans un pod : le
même code fonctionne aux deux endroits. La démonstration crée un cluster
minikube jetable, avec son propre fichier de configuration. Sortie du
script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- serveur d'API : Kubernetes 1.37
   nœud rd-v14 : Debian GNU/Linux 12 (bookworm), containerd://2.3.4
```

## La concurrence optimiste

Chaque objet porte une `resourceVersion`, qui change à chaque écriture.
Un remplacement indique la version lue ; si l'objet a changé depuis, le
serveur refuse :

```text
-- deux administrateurs lisent la même version, puis la remplacent
   alice (lu en …) : accepté, nouvelle version …
   bruno (lu en …) : refusé, 409 Conflict : Operation cannot be fulfilled on configmaps "promotions": the object has been modified; please apply your changes to the latest version and try again
```

C'est le verrou optimiste : personne n'attend, et la seconde écriture ne
peut pas écraser la première sans l'avoir vue. Bruno doit relire, et
refaire sa modification sur la nouvelle version. Les numéros changent à
chaque passage : la sortie les masque.

## L'application côté serveur

Relire et réessayer, c'est fastidieux pour un programme qui veut seulement
dire « ce champ doit valoir ceci ». L'**application côté serveur**
(server-side apply) envoie seulement les champs qu'on veut fixer, sous un
**nom de gestionnaire**. Le serveur fusionne, et retient qui possède quel
champ :

```text
-- application côté serveur : chaque gestionnaire possède ses champs
   equipe-marketing veut remise=25 : refusé, 409 Conflict :
     Apply failed with 1 conflict: conflict with "console-admin" using v1: .data.remise
   données : {"livraison": "offerte", "remise": "15"}
   gestionnaire equipe-logistique  Apply   f:livraison
   gestionnaire console-admin      Update  f:remise
```

L'équipe logistique a ajouté `livraison` sans toucher à `remise`.
L'équipe marketing, qui veut changer `remise`, est arrêtée : le champ
appartient à `console-admin`, et le message le dit. Pour passer outre,
il faut le demander explicitement (`force`) : c'est ce que fera
l'opérateur, propriétaire légitime de ce qu'il crée.
