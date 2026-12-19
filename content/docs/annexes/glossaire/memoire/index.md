---
title: "B.2 La mémoire et la concurrence"
weight: 2
---

# B.2 La mémoire et la concurrence

## La mémoire

| Dans ce livre | En anglais | Ce que c'est | Chapitre |
|---|---|---|---|
| pile | *stack* | la mémoire des appels de fonction, allouée et rendue en déplaçant un pointeur | [I.3](../../../decouvrir/go-et-rust/memoire/) |
| tas | *heap* | la mémoire allouée à la demande, pour les valeurs de taille variable ou qui survivent à l'appel | [I.3](../../../decouvrir/go-et-rust/memoire/) |
| ramasse-miettes | *garbage collector* | le mécanisme qui libère la mémoire inutilisée pendant l'exécution ; Rust n'en a pas | [I.1](../../../decouvrir/introduction/) |
| abstraction à coût nul | *zero-cost abstraction* | une construction de haut niveau qui compile en un code aussi rapide que l'équivalent écrit à la main | [II.10](../../../langage/iterateurs/cout/) |
| boîte | *box* (`Box<T>`) | un pointeur qui possède une valeur sur le tas | [II.12](../../../langage/pointeurs/boite/) |
| comptage de références | *reference counting* (`Rc`, `Arc`) | la propriété partagée : la valeur est libérée quand le dernier propriétaire disparaît | [II.12](../../../langage/pointeurs/partage/) |
| référence faible | *weak reference* (`Weak`) | un pointeur qui ne compte pas comme propriétaire, et casse les cycles | [II.12](../../../langage/pointeurs/cycles/) |
| mutabilité intérieure | *interior mutability* (`Cell`, `RefCell`) | la modification à travers une référence partagée, vérifiée à l'exécution | [II.12](../../../langage/pointeurs/partage/) |
| garde | *guard* | une valeur qui donne un accès (un verrou, un emprunt de `RefCell`) et le rend en étant libérée | [II.13](../../../langage/concurrence/partage/) |
| RAII | *Resource Acquisition Is Initialization* | le principe qui lie une ressource à la durée de vie d'une valeur, rendue par `Drop` | [II.3](../../../langage/possession/liberation/) |

## Les threads

| Dans ce livre | En anglais | Ce que c'est | Chapitre |
|---|---|---|---|
| *thread* (gardé), fil d'exécution | *thread* | un fil d'exécution du système, avec sa propre pile | [II.13](../../../langage/concurrence/threads/) |
| course de données | *data race* | deux accès simultanés à la même mémoire, dont une écriture, sans synchronisation ; Rust la refuse à la compilation | [II.13](../../../langage/concurrence/) |
| situation de course | *race condition* | un résultat qui dépend de l'ordre d'exécution, erreur de logique que Rust n'empêche pas | [II.13](../../../langage/concurrence/partage/) |
| verrou | *mutex*, *lock* | une protection qui ne laisse qu'un thread à la fois accéder à une donnée | [II.13](../../../langage/concurrence/partage/) |
| empoisonnement | *poisoning* | l'état d'un `Mutex` dont le détenteur a paniqué : la donnée est peut-être incohérente | [II.7](../../../langage/erreurs/resultat/) |
| interblocage | *deadlock* | deux threads qui attendent chacun un verrou tenu par l'autre | [II.4](../../../langage/emprunts/concurrence/) |
| atomique | *atomic* | un type dont les opérations sont indivisibles sans verrou, comme `AtomicU64` | [II.13](../../../langage/concurrence/canaux/) |
| canal | *channel* | une file pour envoyer des valeurs d'un thread ou d'une tâche à l'autre | [II.13](../../../langage/concurrence/canaux/) |
| `Send`, `Sync` (gardés) | *Send*, *Sync* | les traits qui disent qu'une valeur peut changer de thread, ou être partagée entre threads | [II.13](../../../langage/concurrence/) |

## L'asynchrone

| Dans ce livre | En anglais | Ce que c'est | Chapitre |
|---|---|---|---|
| futur | *future* (`Future`) | un calcul qui progresse quand on l'attend avec `.await`, et ne fait rien sinon | [II.14](../../../langage/asynchrone/futures/) |
| tâche | *task* | un futur confié à l'exécuteur, qui le fait progresser indépendamment des autres | [III.5](../../../bibliotheque/tokio/taches/) |
| exécuteur, environnement d'exécution | *executor*, *runtime* | la bibliothèque qui fait progresser les tâches, comme tokio | [II.14](../../../langage/asynchrone/) |
| épinglage | *pinning* (`Pin`) | la garantie qu'une valeur ne sera plus déplacée en mémoire, nécessaire à certains futurs | [II.14](../../../langage/asynchrone/futures/) |
| annulation | *cancellation* | l'abandon d'un futur en le libérant, par exemple par `select!` ou un délai | [III.5](../../../bibliotheque/tokio/arret/) |
| contre-pression | *backpressure* | le ralentissement de l'émetteur quand le récepteur ne suit pas, par un canal borné | [III.5](../../../bibliotheque/tokio/canaux/) |

## `unsafe` et les autres langages

| Dans ce livre | En anglais | Ce que c'est | Chapitre |
|---|---|---|---|
| code `unsafe` | *unsafe code* | un bloc où le programmeur garantit lui-même des règles que le compilateur ne peut pas vérifier | [II.17](../../../langage/ffi/unsafe/) |
| comportement indéfini | *undefined behavior* | une exécution que le langage ne définit pas, après laquelle tout peut arriver | [II.17](../../../langage/ffi/miri/) |
| pointeur brut | *raw pointer* (`*const T`, `*mut T`) | un pointeur sans garantie de validité, déréférencé seulement dans `unsafe` | [II.17](../../../langage/ffi/unsafe/) |
| interface avec les fonctions étrangères | *FFI*, *foreign function interface* | les appels entre Rust et un autre langage, par la convention d'appel du C | [II.17](../../../langage/ffi/appeler-c/) |
| Miri (gardé) | *Miri* | l'interpréteur qui exécute les tests et détecte le comportement indéfini | [II.17](../../../langage/ffi/miri/) |
