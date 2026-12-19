---
title: "V.16 Rust et l'IA"
bookCollapseSection: true
weight: 16
---

# Chapitre V.16 — Rust et l'IA

Les modèles de langage s'entraînent en Python, mais une fois entraînés, ce
ne sont que des fichiers de nombres et une suite de multiplications de
matrices. Rust peut les **exécuter** : sans interpréteur, dans un binaire
de quelques mégaoctets, sur le serveur ou sur un poste. Et il peut leur
donner des **outils** : le protocole MCP (Model Context Protocol) décrit
comment un assistant découvre et appelle les fonctions d'un programme.

## Le fil rouge : un assistant pour la boutique

La boutique veut un assistant qui renseigne les clients sur les produits,
une recherche qui comprenne « de quoi moudre mon café », et que ces
fonctions restent sous son contrôle : le stock et les réservations ne
doivent dépendre ni de l'humeur d'un modèle, ni d'un service extérieur.
Tout tourne en local, sur le processeur d'un portable, avec des modèles
publics.

| Ce qu'on mesure | Résultat |
|---|---|
| un modèle de 0,5 milliard de paramètres, sur le processeur | 6 jetons par seconde |
| le même modèle, interrogé sur le prix du moulin | « environ 150 € » ; le vrai prix est 34,90 € |
| recherche par mots, sur 6 questions de clients | 1 bonne réponse en tête |
| recherche par plongements, trois tailles de modèle | 3, 2 et 4 bonnes réponses sur 6 |
| le modèle avec les outils MCP de la boutique | bon outil, bons arguments, vrai prix ; le serveur refuse ce qui n'est pas en stock |

## Plan du chapitre

1. [Un modèle de langage](modele/) : des jetons, une prédiction à la
   fois, et ce que le modèle ne sait pas.
2. [Chercher par le sens](plongements/) : des plongements, une similarité,
   et une évaluation honnête.
3. [Un serveur MCP](mcp/) : donner des outils au modèle, et garder les
   règles dans le code.
