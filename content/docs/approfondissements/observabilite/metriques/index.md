---
title: "V.7.2 Des métriques"
weight: 2
---

# V.7.2 Des métriques

## Pourquoi des métriques, quand on a des traces

Une trace raconte une requête ; une métrique résume toutes les requêtes.
On n'envoie souvent qu'une fraction des traces (échantillonnage), mais
chaque requête compte dans les métriques. Une métrique coûte quelques
octets, quel que soit le trafic : c'est elle qui déclenche les alertes.

La **méthode RED** dit quoi mesurer pour chaque service qui reçoit des
requêtes : le débit (**R**ate), les erreurs (**E**rrors), la durée
(**D**uration). Deux métriques suffisent : un compteur par route et par
statut, et un histogramme des durées par route. Le middleware de la page
précédente les enregistre, avec la crate `metrics` et son exportateur
Prometheus ([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/observabilite/src/lib.rs)) :

```rust
    metrics::counter!("http_requetes_total", "route" => etiquette.clone(), "statut" => statut.as_u16().to_string()).increment(1);
    metrics::histogram!("http_duree_secondes", "route" => etiquette).record(duree);
```

Prometheus vient lire la page `/metrics` de chaque service à intervalle
régulier. Sortie du script [`demo.sh`](../traces/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- 4 requêtes, puis curl /metrics (vitrine)
   http_requetes_total{route="/fiche/{reference}",statut="200"} 3
   http_requetes_total{route="/fiche/{reference}",statut="404"} 1
   http_duree_secondes_bucket{route="/fiche/{reference}",le="0.025"} 0
   http_duree_secondes_bucket{route="/fiche/{reference}",le="0.05"} 4
   http_duree_secondes_count{route="/fiche/{reference}"} 4
```

Un compteur ne fait que monter : c'est Prometheus qui en déduit un débit
(`rate(http_requetes_total[5m])`) et un taux d'erreur. L'histogramme ne
garde pas chaque durée, mais le nombre de requêtes sous chaque seuil
(`le`, *less or equal*) : aucune des 4 sous 25 ms, toutes sous 50 ms. On
en tire des percentiles approchés (`histogram_quantile(0.99, …)`), et
surtout on peut **additionner** les histogrammes de dix instances, ce
qu'on ne peut pas faire avec des percentiles calculés par chaque instance.
Les seuils se choisissent autour de l'objectif : si la fiche doit répondre
en 100 ms, il faut des seuils de part et d'autre de 100 ms.

## L'explosion de cardinalité

Chaque combinaison de valeurs d'étiquettes est une **série temporelle**
distincte, que Prometheus stocke et indexe. Que se passe-t-il si l'on
étiquette par chemin plutôt que par route ?

```text
-- 200 références différentes, étiquette « route » : 12 séries temporelles
-- 200 références différentes, étiquette « chemin » : 2400 séries temporelles
```

Avec la route, 12 séries : un compteur pour le statut 404, et
l'histogramme (8 seuils, plus `+Inf`, la somme et le compte). Avec le
chemin, 12 séries **par référence** : 2 400 pour 200 références, et autant
de plus pour chaque nouvelle référence, ou chaque robot qui essaie des
adresses au hasard. Un catalogue de 50 000 produits, multiplié par les
instances et les statuts, suffit à faire tomber un Prometheus.

La règle : une étiquette prend un **petit nombre de valeurs connues
d'avance** (route, méthode, statut, région). Un identifiant de client, de
commande ou de produit n'est jamais une étiquette de métrique : il va dans
les traces et les journaux, qui sont faits pour ça.
