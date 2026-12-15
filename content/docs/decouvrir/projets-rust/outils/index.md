---
title: "I.2.3 Les outils du développeur"
weight: 3
---

# I.2.3 Les outils du développeur

## Des outils réécrits pour d'autres langages

L'équipe de la boutique a aussi un service en Python : les recommandations
de produits. Sur le poste de ses développeurs, les outils Python les plus
utilisés depuis quelques années ne sont plus écrits en Python, mais en Rust :

| Outil | Remplace | Ce qu'en dit son README |
|---|---|---|
| [uv](https://github.com/astral-sh/uv) | pip, venv, pip-tools, pyenv… | « 10 à 100 fois plus rapide que pip » |
| [ruff](https://github.com/astral-sh/ruff) | Flake8, Black, isort… | « 10 à 100 fois plus rapide » que les analyseurs et formateurs existants |

Le mouvement n'est pas propre à Python. Dans l'écosystème JavaScript, SWC,
Biome, Rspack, Rolldown et Oxc reprennent le rôle de Babel, ESLint, Prettier
et webpack. Pour la recherche dans le code, ripgrep est celui qu'utilise la
recherche de Visual Studio Code. Et les outils de Rust lui-même, le
compilateur `rustc` et Cargo, sont écrits en Rust.

> [!WARNING]
> « 10 à 100 fois plus rapide » est l'affirmation des auteurs, sur leurs
> propres bancs d'essai. Le gain réel dépend de la tâche. Mieux vaut mesurer
> sur la sienne : c'est ce que fait la démonstration ci-dessous.

## La démonstration

Créer un environnement virtuel est une tâche de tous les jours : à chaque
nouveau projet, à chaque intégration continue, à chaque `tox`. Le script
[`demo.sh`](demo.sh) crée un environnement nu (sans installer pip, donc sans
réseau) avec l'outil standard, `python3 -m venv`, puis avec `uv venv`. Chaque
commande est lancée une fois pour chauffer le cache, puis dix fois. Sortie
complète : [`resultats.txt`](resultats.txt).

```text
== machine : Intel(R) Core(TM) i9-9880H CPU @ 2.30GHz, 16 fils
== Python 3.14.4
== uv 0.13.14 (x86_64-unknown-linux-gnu)
== dossier temporaire : tmpfs

commande                           médiane       min       max
python3 -c pass (démarrage)         16.7ms    14.8ms    21.6ms
python3 -m venv --without-pip       83.1ms    69.9ms    96.9ms
uv venv                             13.0ms    11.3ms    14.0ms
```

uv crée l'environnement **environ six fois plus vite**. Le seul démarrage de
l'interpréteur Python, mesuré par la première ligne, ne coûte que 17 ms. Le
reste de l'écart vient donc du travail lui-même : un programme compilé en code
machine, contre un module Python interprété.

Conditions : un portable de 2019 sous Linux, dossier temporaire en mémoire
(tmpfs), cache chaud. D'un passage du script à l'autre, les médianes ont varié
de quelques millisecondes, sans changer le rapport. Sur un disque, les deux
outils sont plus lents, et l'écart peut se réduire.

> [!NOTE]
> Treize millisecondes contre quatre-vingts, c'est imperceptible pour une
> personne. C'est sensible pour une intégration continue qui crée des
> centaines d'environnements par jour. Le gain d'uv est surtout ailleurs, dans
> la résolution et l'installation des dépendances, en parallèle et avec un
> cache global. Ces opérations demandent le réseau : elles ne sont pas
> mesurées ici.

## Pourquoi ces réécritures réussissent

Ces outils ont des points communs, qui expliquent pourquoi Rust s'impose
pour ce genre de programme :

- **un démarrage immédiat** : un binaire natif, sans interpréteur ni machine
  virtuelle à lancer. Pour un outil appelé des milliers de fois par jour,
  c'est l'essentiel ;
- **un seul fichier à distribuer** : pas d'environnement d'exécution à
  installer avant l'outil. C'est aussi un argument de Go ;
- **un parallélisme sans crainte** : analyser des milliers de fichiers sur
  tous les cœurs, sans course aux données (voir le
  [chapitre I.1](../../introduction/compilateur/)) ;
- **pas de pause** : pas de ramasse-miettes pour interrompre un travail court
  et intense.

Réécrire reste un pari coûteux : ces projets ont été réécrits par de petites
équipes, sur plusieurs années, en visant la compatibilité avec l'outil qu'ils
remplaçaient.

## Ce qu'il faut retenir du chapitre

- **Rust est dans les systèmes que tout le monde utilise.** Linux, Android,
  Windows, Chrome, Firefox : depuis décembre 2025, il n'est plus expérimental
  dans le noyau Linux.
- **La stratégie gagnante est d'écrire le nouveau code en Rust.** Android a
  fait passer ses failles mémoire de 76 % à 24 % sans tout réécrire.
- **On remplace d'abord le composant le plus exposé.** Les polices web dans
  Chrome, le proxy de Cloudflare, le moniteur de machines virtuelles de Lambda.
- **Les gains publiés mêlent langage et architecture.** Pingora ou Discord ont
  aussi changé de conception ; un chiffre de réécriture ne mesure pas le
  langage seul.
- **Les outils de développement en Rust se mesurent sur sa propre tâche.** Ici,
  un environnement Python est créé en 13 ms au lieu de 83 ms.
