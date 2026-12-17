---
title: "II.7 La gestion des erreurs"
bookCollapseSection: true
weight: 7
---

# Chapitre II.7 — La gestion des erreurs

Rust n'a pas d'exceptions. Une fonction qui peut échouer le dit dans sa
signature, en rendant un **`Result<T, E>`** : soit la valeur (`Ok`), soit une
erreur (`Err`). L'appelant ne peut pas utiliser la valeur sans avoir décidé
quoi faire de l'erreur. Pour les bugs, les situations qui ne devraient jamais
arriver, il reste la **panique**, qui arrête le fil d'exécution.

Deux outils rendent ce modèle supportable au quotidien : l'opérateur **`?`**,
qui remonte une erreur à l'appelant en une lettre, et le trait **`From`**,
qui convertit au passage une erreur d'une bibliothèque en erreur du
programme.

## Le fil rouge : la commande qui échoue

Commander trois paquets de café peut échouer de quatre façons : la quantité
saisie est illisible, le produit n'existe pas, le stock ne suffit pas, ou le
paiement est refusé. Le service de paiement, lui, peut aussi être
injoignable : la commande est alors mise en attente plutôt que refusée.

| Façon d'écrire l'erreur | Lignes |
|---|---|
| à la main : `enum`, `Display`, `Error`, deux `From` | 48 |
| avec thiserror, mêmes messages, mêmes conversions | 15 |

## Plan du chapitre

1. [`Result` ou panique](resultat/) : deux sortes d'échec, `unwrap` et
   `expect`, le `Result` ignoré.
2. [Propager avec `?`](propagation/) : une erreur à variantes, `From`, la
   chaîne des sources.
3. [thiserror et anyhow](bibliotheques/) : une bibliothèque définit ses
   erreurs, un programme les raconte.
