---
title: "VI. Exercices corrigés"
bookCollapseSection: true
weight: 6
---

# Partie VI — Exercices corrigés

Des exercices à la fin de chaque chapitre des parties II et III, avec leurs solutions testées dans `exemples/`.

- **VI.1** [Variables, mutabilité et types](langage/variables/) : convertir
  la quantité de l'entrepôt sans la tronquer, un total et un stock qui ne
  débordent pas, et le masquage pour nettoyer une saisie.

- **VI.2** [Expressions et contrôle de flux](langage/expressions/) : des
  frais de port en une expression, le transporteur choisi par un `match` sur
  un tuple, et le premier créneau libre trouvé par un bloc étiqueté.

- **VI.3** [La possession](langage/possession/) : confirmer une commande
  sans la prendre, copier un montant et cloner une fiche, et une réservation
  de stock rendue par `Drop`, même pendant une panique.

- **VI.4** [Les emprunts](langage/emprunts/) : ajouter un cadeau après avoir
  lu le panier, rendre une référence vers la ligne la plus chère, et deux
  `&mut` disjoints pour un transfert entre entrepôts.

- **VI.5** [Les durées de vie](langage/durees-de-vie/) : rendre par valeur
  ce qu'on crée, annoter une fonction qui choisit entre deux références, et
  importer un fichier de prix sans copier le texte.

- **VI.6** [Structures, énumérations et filtrage par
  motif](langage/enumerations/) : des centimes qu'on ne confond pas avec des
  quantités, l'état d'une commande sans états impossibles, et un code promo
  lu par `let … else` et `@`.

- **VI.7** [La gestion des erreurs](langage/erreurs/) : un prix illisible
  qui dit pourquoi, une ligne de commande dont l'erreur garde sa cause, et
  l'import du fichier avec thiserror.

- **VI.8** [Les traits](langage/traits/) : des moyens de paiement avec
  méthodes par défaut, un reçu au format choisi à l'exécution derrière
  `dyn`, et un produit qui s'affiche, se trie et se déduplique.

- **VI.9** [Les génériques](langage/generiques/) : le plus petit élément
  pour tout type comparable, un dépôt générique dont l'inventaire demande
  `Display`, et des identifiants typés par `PhantomData`.

- **VI.10** [Les closures et les itérateurs](langage/iterateurs/) : le
  chiffre d'affaires en une chaîne d'adaptateurs, le premier produit
  disponible sans appel inutile à l'entrepôt, et un itérateur de créneaux de
  livraison.

- **VI.11** [Les collections](langage/collections/) : des ventes regroupées
  avec `entry`, une file de préparation par `BinaryHeap` et `Reverse`, et
  les références à réapprovisionner par différence d'ensembles.

- **VI.12** [Les pointeurs intelligents](langage/pointeurs/) : des règles de
  port offert récursives avec `Box`, un stock partagé entre deux paniers par
  `Rc<RefCell<_>>`, et un arbre de catégories sans fuite grâce à `Weak`.

- **VI.13** [La concurrence](langage/concurrence/) : un total en parallèle
  sur des emprunts avec `thread::scope`, le dernier moulin disputé sous un
  verrou, et des colis qui circulent par un canal.

- **VI.14** [La programmation asynchrone](langage/asynchrone/) : trois
  services attendus ensemble par `join!`, un paiement abandonné après un
  délai, et trois requêtes simultanées au plus grâce à un sémaphore, dans le
  temps simulé de tokio.

- **VI.15** [Les modules et la visibilité](langage/modules/) : un prix
  protégé par un champ privé, une façade qui réexporte un seul niveau, et un
  trait de paiement scellé.

- **VI.16** [Les macros](langage/macros/) : un catalogue écrit comme une
  table, trois types d'unités générés par une macro, et une règle qui cite
  sa condition grâce à `stringify!`.

- **VI.17** [FFI, unsafe et Miri](langage/ffi/) : une fonction sûre autour
  de `get_unchecked`, vérifiée par Miri, `strlen` appelée par `CString`, et
  `qsort` avec une comparaison écrite en Rust.

- **VI.18** [Le texte](bibliotheque/texte/) : des libellés comparés malgré
  leurs deux formes Unicode, un bon de préparation aligné en colonnes
  d'écran, et des adresses web sans accents.

- **VI.19** [Fichiers et flux](bibliotheque/fichiers/) : un journal lu ligne
  à ligne depuis tout `BufRead`, un export dont l'erreur du dernier vidage
  n'est pas perdue, et des erreurs qui disent le fichier et la ligne.

- **VI.20** [Le temps](bibliotheque/temps/) : un panier réservé quinze
  minutes sur l'horloge monotone, le délai de rétractation en jours civils,
  et la nuit où 2 h 30 n'existe pas.

- **VI.21** [La sérialisation](bibliotheque/serialisation/) : une
  notification de paiement lue strictement, un journal d'événements tolérant
  aux types inconnus, et un prix accepté en centimes ou en euros.

- **VI.22** [Tokio](bibliotheque/tokio/) : un stock tenu par un acteur avec
  `mpsc` et `oneshot`, une remise diffusée par `watch`, et un préparateur
  qui s'arrête sans couper un colis.

- **VI.23** [HTTP](bibliotheque/http/) : une fiche produit axum avec ses
  erreurs typées testée sans réseau, les statuts d'un corps JSON refusé, et
  la décision de réessayer un paiement.

- **VI.24** [Les traces](bibliotheque/traces/) : un refus de paiement en
  événement structuré, en texte et en JSON, le contexte d'une commande porté
  par un span, et un numéro de carte qui ne fuit pas.

- **VI.25** [Les tests](bibliotheque/tests/) : des frais de port testés par
  une table de cas, une remise répartie vérifiée par proptest, et des
  e-mails de confirmation testés par une doublure.

- **VI.26** [Tour d'horizon](bibliotheque/horizon/) : les options d'un outil
  d'import décrites par clap, les numéros de commande retrouvés par regex,
  et des commandes de test reproductibles totalisées par rayon.
