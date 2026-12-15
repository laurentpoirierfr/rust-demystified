---
title: "I.2.1 Les systèmes : noyaux et navigateurs"
weight: 1
---

# I.2.1 Les systèmes : noyaux et navigateurs

## Android : écrire le nouveau code en Rust

La cliente commande depuis un téléphone Android. C'est le cas le mieux
documenté de l'industrie. En 2019, les erreurs de sûreté mémoire
représentaient **76 %** des vulnérabilités d'Android. En 2024, elles n'en
représentent plus que **24 %**, bien en dessous des 70 % habituels
([Google, septembre
2024](https://security.googleblog.com/2024/09/eliminating-memory-safety-vulnerabilities-Android.html)).

Google n'a pas réécrit Android. La stratégie, qu'il appelle *Safe Coding*,
est plus économe : **écrire le nouveau code dans un langage sûr**, Rust ou
Kotlin, et laisser vieillir l'ancien code C et C++. Le même article fait une
observation qui justifie ce choix : les vulnérabilités se concentrent dans le
code récent. Un code ancien, déjà exploré et corrigé, en contient de moins en
moins. Ne plus ajouter de code dangereux suffit à faire baisser la courbe.

> [!NOTE]
> Google attribue la baisse à deux causes à la fois : la part croissante de
> Rust dans le nouveau code, et le vieillissement de l'ancien. Le chiffre ne
> mesure pas Rust seul.

## Linux : la fin de l'expérience

Le noyau Linux accepte du Rust depuis la version 6.1, fin 2022, à titre
expérimental. En décembre 2025, le sommet des mainteneurs du noyau a conclu
l'expérience : Rust fait désormais partie du noyau, et la mention
« expérimental » a été retirée de la documentation
([LWN](https://lwn.net/Articles/1049831/)). Le Rust y sert d'abord aux
pilotes « feuilles » (réseau, stockage, NVMe…), qui dépendent du reste du
noyau sans que le reste dépende d'eux.

## Windows : du Rust dans le noyau, et une panique utile

Microsoft a récrit en Rust une partie de `win32k`, le composant graphique du
noyau de Windows : le pilote `win32kbase_rs.sys` (le suffixe `_rs` marque la
version Rust) gère les régions de l'interface graphique GDI. Il est apparu en
2023 dans les préversions de Windows 11. Microsoft publie aussi
`windows-drivers-rs`, pour écrire des pilotes en Rust
([Microsoft](https://techcommunity.microsoft.com/blog/WindowsDriverDev/towards-rust-in-windows-drivers/4449718)).

En 2025, ce pilote a eu une faille : un accès hors des bornes d'un tableau.
En C, la même erreur aurait écrit en dehors du tableau, et pu servir à
prendre le contrôle de la machine. En Rust, le contrôle des bornes a provoqué
une **panique**, qui a arrêté le système : un écran bleu. Microsoft l'a classée
en déni de service, gravité modérée.

> [!WARNING]
> Rust n'empêche pas les bugs. Il change leur nature : un accès hors limites
> devient un arrêt net et immédiat, au lieu d'une corruption silencieuse et
> exploitable. Pour un noyau, un arrêt reste un incident.

## Les navigateurs : là où arrive le contenu hostile

Un navigateur lit en permanence des données venues d'inconnus : pages, images,
polices. C'est la cible préférée des attaquants, et la raison des 70 % de
Chromium vus au [chapitre I.1](../../introduction/memoire/).

- **Chrome** remplace FreeType, la bibliothèque C qui lisait les polices, par
  **Skrifa**, écrite en Rust. Depuis Chrome 133 (février 2025), toutes les
  polices web passent par elle sous Linux, Android et ChromeOS
  ([Chrome for Developers, mars
  2025](https://developer.chrome.com/blog/memory-safety-fonts)). Une police
  téléchargée depuis une page est exactement le genre de fichier piégé qu'un
  attaquant fabrique.
- **Firefox** a été le premier navigateur à embarquer du Rust à grande
  échelle. Le langage est né chez Mozilla, et Stylo, son moteur de styles CSS,
  issu du projet de navigateur expérimental Servo, est livré depuis
  Firefox 57, en 2017.

Le même motif revient partout : on ne réécrit pas un navigateur, on remplace
le composant qui lit les données les plus dangereuses.

La [page suivante](../infrastructure/) quitte le téléphone de la cliente pour
le réseau et les serveurs.
