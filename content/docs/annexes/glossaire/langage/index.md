---
title: "B.1 Le langage"
weight: 1
---

# B.1 Le langage

## Possession et emprunts

| Dans ce livre | En anglais | Ce que c'est | Chapitre |
|---|---|---|---|
| possession | *ownership* | la règle selon laquelle chaque valeur a un seul propriétaire, qui la libère en sortant de sa portée | [II.3](../../../langage/possession/) |
| propriétaire | *owner* | la variable, ou la valeur englobante, responsable de libérer une valeur | [II.3](../../../langage/possession/proprietaire/) |
| déplacement | *move* | le transfert de la propriété lors d'une affectation ou d'un appel ; l'ancienne variable n'est plus utilisable | [II.3](../../../langage/possession/proprietaire/) |
| copie | *copy* (`Copy`) | la duplication implicite, octet par octet, d'une valeur sans ressource à libérer | [II.3](../../../langage/possession/copie/) |
| clonage | *clone* (`Clone`) | la duplication explicite, éventuellement coûteuse, par `.clone()` | [II.3](../../../langage/possession/copie/) |
| libération | *drop* (`Drop`) | la destruction d'une valeur à la fin de sa portée, avec le code de `Drop` s'il existe | [II.3](../../../langage/possession/liberation/) |
| emprunt | *borrow* | l'accès à une valeur par une référence, sans en prendre la propriété | [II.4](../../../langage/emprunts/) |
| référence partagée | *shared reference* (`&T`) | un emprunt en lecture ; plusieurs peuvent coexister | [II.4](../../../langage/emprunts/references/) |
| référence modifiable, exclusive | *mutable reference* (`&mut T`) | un emprunt en écriture ; il exclut tout autre emprunt de la même valeur | [II.4](../../../langage/emprunts/regle/) |
| vérificateur d'emprunts | *borrow checker* | la partie du compilateur qui vérifie la règle des emprunts et les durées de vie | [II.4](../../../langage/emprunts/) |
| durée de vie | *lifetime* (`'a`) | la portion du programme pendant laquelle une référence est valable | [II.5](../../../langage/durees-de-vie/) |
| élision des durées de vie | *lifetime elision* | les règles qui permettent d'omettre les annotations dans les cas courants | [II.5](../../../langage/durees-de-vie/annotations/) |
| pointeur pendant | *dangling pointer* | une référence vers une valeur déjà libérée, que Rust refuse à la compilation | [II.5](../../../langage/durees-de-vie/) |

## Types et filtrage

| Dans ce livre | En anglais | Ce que c'est | Chapitre |
|---|---|---|---|
| liaison | *binding* | l'association d'un nom à une valeur par `let` | [II.1](../../../langage/variables/liaisons/) |
| masquage | *shadowing* | la déclaration d'une nouvelle variable du même nom, qui cache la précédente | [II.1](../../../langage/variables/liaisons/) |
| débordement | *overflow* | un résultat entier hors de son type : panique en mode `dev`, enroulement en `release` | [II.1](../../../langage/variables/debordement/) |
| expression | *expression* | ce qui produit une valeur ; en Rust, `if`, `match` et les blocs en sont | [II.2](../../../langage/expressions/expressions/) |
| instruction | *statement* | ce qui ne produit pas de valeur, comme un `let` ou une expression suivie de `;` | [II.2](../../../langage/expressions/expressions/) |
| structure | *struct* | un type composé de champs nommés, ou numérotés pour une structure tuple | [II.6](../../../langage/enumerations/structures/) |
| énumération, variante | *enum*, *variant* | un type dont la valeur est l'une de plusieurs variantes, chacune avec ses données | [II.6](../../../langage/enumerations/etats/) |
| filtrage par motif | *pattern matching* | la comparaison d'une valeur à des motifs, avec décomposition, par `match`, `if let` ou `let … else` | [II.6](../../../langage/enumerations/filtrage/) |
| motif | *pattern* | la forme comparée à une valeur : littéral, intervalle, structure, variante, `_` | [II.6](../../../langage/enumerations/filtrage/) |
| exhaustivité | *exhaustiveness* | l'obligation pour un `match` de couvrir toutes les valeurs possibles | [II.6](../../../langage/enumerations/filtrage/) |
| type enveloppe | *newtype* | une structure tuple à un champ, qui donne un type distinct à une valeur existante | [V.1](../../../approfondissements/idiomatique/types/) |
| panique | *panic* | l'arrêt d'un thread sur une erreur de programmation, avec déroulement de la pile | [II.7](../../../langage/erreurs/) |
| propagation | *propagation* (`?`) | le renvoi d'une erreur à l'appelant, converti par `From` | [II.7](../../../langage/erreurs/propagation/) |

## Traits, génériques et macros

| Dans ce livre | En anglais | Ce que c'est | Chapitre |
|---|---|---|---|
| *trait* (gardé) | *trait* | un ensemble de méthodes qu'un type s'engage à fournir | [II.8](../../../langage/traits/) |
| méthode par défaut | *default method* | une méthode écrite dans le trait, que chaque implémentation peut remplacer | [II.8](../../../langage/traits/definir/) |
| règle de l'orphelin | *orphan rule* | l'interdiction d'implémenter un trait étranger pour un type étranger | [II.8](../../../langage/traits/definir/) |
| objet de trait | *trait object* (`dyn Trait`) | une valeur dont le type exact n'est connu qu'à l'exécution, appelée par une table de méthodes | [II.8](../../../langage/traits/dynamique/) |
| table de méthodes | *vtable* | la table de pointeurs de fonctions qui accompagne un objet de trait | [II.8](../../../langage/traits/dynamique/) |
| compatible `dyn` | *dyn compatible* (anciennement *object safe*) | se dit d'un trait utilisable en `dyn` : pas de méthode générique, pas de `Self` rendu | [II.8](../../../langage/traits/dynamique/) |
| générique | *generic* | un type ou une fonction paramétré par d'autres types | [II.9](../../../langage/generiques/) |
| contrainte | *trait bound* | l'exigence qu'un paramètre de type implémente un trait (`T: Ord`) | [II.9](../../../langage/generiques/contraintes/) |
| monomorphisation | *monomorphization* | la compilation d'une copie du code générique par type utilisé | [II.9](../../../langage/generiques/monomorphisation/) |
| type associé | *associated type* | un type déclaré dans un trait et fixé par chaque implémentation, comme `Iterator::Item` | [IV.3](../../../evolution/edition-2021/gat/) |
| fermeture | *closure* | une fonction anonyme qui capture des variables de son environnement | [II.10](../../../langage/iterateurs/fermetures/) |
| itérateur, adaptateur | *iterator*, *adapter* | une source de valeurs à la demande, et les méthodes qui la transforment (`map`, `filter`) | [II.10](../../../langage/iterateurs/) |
| paresseux | *lazy* | qui ne calcule rien tant qu'on ne consomme pas le résultat | [II.10](../../../langage/iterateurs/paresse/) |
| trait scellé | *sealed trait* | un trait public que seule sa crate peut implémenter | [VI.15](../../../exercices/langage/modules/scelle/) |
| macro déclarative | *declarative macro* (`macro_rules!`) | une macro écrite par motifs, développée à la compilation | [II.16](../../../langage/macros/declaratives/) |
| macro procédurale | *procedural macro* | une macro écrite en Rust, qui transforme le code source ; `derive` en est une | [II.16](../../../langage/macros/procedurales/) |
| dérivation | *derive* | la génération automatique d'une implémentation par `#[derive(…)]` | [II.16](../../../langage/macros/procedurales/) |
| hygiène | *hygiene* | la règle qui empêche les noms d'une macro de se mêler à ceux de l'appelant | [II.16](../../../langage/macros/declaratives/) |
