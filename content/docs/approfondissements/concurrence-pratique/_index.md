---
title: "V.2 Concurrence en pratique"
bookCollapseSection: true
weight: 2
---

# Chapitre V.2 — Concurrence en pratique

Les outils sont connus : les threads et les canaux de la bibliothèque
standard (chapitre II.13), Tokio (chapitre III.5), rayon (chapitre III.9).
Ce chapitre les met devant trois situations réelles de la boutique. Dans
chacune, la solution évidente fonctionne mais déçoit, et la mesure montre
pourquoi.

## Le fil rouge : trois goulots

- **Le calcul nocturne** des recommandations : 2 000 produits, mais les plus
  populaires ont cent fois plus d'avis à analyser que les autres.
- **La préparation** : un million de commandes réparties entre quatre
  préparateurs, et un client qui produit plus vite que le service ne
  consomme.
- **Le paiement** : cent paiements à envoyer à un prestataire qui n'en
  accepte que huit à la fois.

| Ce qu'on mesure | Résultat |
|---|---|
| calcul inégal : 16 tranches fixes, `par_iter`, `with_max_len(1)` | × 1,8, × 2,6, × 5,9 |
| le même travail réparti également, `par_iter` | × 12,3 |
| 4 consommateurs : `mpsc` derrière un `Mutex`, puis crossbeam | 406 ms, puis 107 ms |
| commandes en attente, canal borné à 64, puis non borné | 64, puis 19 988 |
| 100 paiements sans limite, puis avec `Semaphore(8)` | 92 refus, puis 0 |

Mesures sur un Intel Core i9-9880H (8 cœurs, 16 threads matériels) ; d'une
exécution à l'autre, les durées varient de 10 à 20 %.

## Plan du chapitre

1. [Répartir un calcul inégal](repartition/) : pourquoi des tranches fixes
   échouent, comment rayon découpe, et quand l'aider.
2. [Des canaux entre threads](canaux/) : plusieurs consommateurs avec
   crossbeam, la contre-pression d'un canal borné, attendre sur plusieurs
   canaux.
3. [Limiter les appels simultanés](limiter/) : le sémaphore de Tokio devant
   un service externe, et un guide pour choisir l'outil.
