---
title: "II.3 La possession"
bookCollapseSection: true
weight: 3
---

# Chapitre II.3 — La possession

La possession (*ownership*) est l'idée centrale de Rust : celle qui lui
permet de se passer d'un ramasse-miettes sans laisser le programmeur libérer
la mémoire à la main. Le [chapitre I.1](../../decouvrir/introduction/memoire/)
a montré le problème qu'elle règle, et le
[chapitre I.3](../../decouvrir/go-et-rust/memoire/) ce qu'elle coûte face à
Go. Ce chapitre en donne les règles :

1. chaque valeur a **un propriétaire**, et un seul à la fois ;
2. la propriété se **déplace** : à l'affectation, au passage à une fonction,
   au retour d'une fonction ;
3. quand le propriétaire sort de sa portée, la valeur est **libérée**.

Le compilateur vérifie ces règles à la compilation. À l'exécution, il n'en
reste rien : ni compteur, ni ramasse-miettes, ni pause.

## Le fil rouge : le panier devient une commande

Le client valide son panier : ses lignes deviennent celles de la commande.
Elles ne sont pas recopiées ; elles changent de propriétaire. Le code qui
réutilise ensuite le panier par mégarde est refusé.

| Opération | Coût mesuré, panier de 100 000 lignes |
|---|---|
| déplacer le panier | sous la résolution de la mesure (moins de 20 ns) |
| le cloner | 3,4 ms |

Une réservation de stock, enfin, se libère d'elle-même à la fin de sa
portée, même quand le paiement échoue sur une panique.

## Plan du chapitre

1. [Un seul propriétaire](proprietaire/) : la pile et le tas, le
   déplacement, l'erreur E0382.
2. [`Copy` et `Clone`](copie/) : ce qui se copie seul, ce qui se duplique,
   et ce que cela coûte.
3. [`Drop` : la libération déterministe](liberation/) : la réservation de
   stock, l'ordre de libération, `drop()` et les paniques.
