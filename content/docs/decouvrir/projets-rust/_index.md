---
title: "I.2 Les grands projets écrits en Rust"
bookCollapseSection: true
weight: 2
---

# Chapitre I.2 — Les grands projets écrits en Rust

Rust n'est plus un langage d'essai. Il tourne dans le noyau Linux, dans
Android et Windows, dans Chrome et Firefox, dans le réseau de Cloudflare et
sous AWS Lambda. Il a aussi pris une place visible dans les outils des
développeurs. Ce chapitre fait le tour de ces projets : ce qui a été réécrit,
pourquoi, et ce que les équipes ont mesuré. Les chiffres viennent des
équipes elles-mêmes. Chaque page dit d'où ils viennent, et ce qu'ils ne
prouvent pas.

## Le fil rouge : une commande, de bout en bout

Une cliente commande un moulin à café depuis son téléphone. Sa commande
traverse plusieurs couches, et du Rust tourne dans presque toutes :

| Couche | Ce qui tourne | Où le Rust est entré |
|---|---|---|
| Le téléphone de la cliente | Android, Chrome | composants système d'Android, lecture des polices web dans Chrome |
| Le réseau | le proxy de Cloudflare | Pingora, qui a remplacé NGINX |
| Le nuage | les fonctions qui envoient l'e-mail de confirmation | Firecracker, sous AWS Lambda |
| Le serveur | Linux | des pilotes du noyau |
| Le poste du développeur | Python, ses paquets et ses analyseurs | uv, ruff |

Résultats clés :

| Projet | Chiffre publié | Source |
|---|---|---|
| Android | failles mémoire : 76 % des vulnérabilités en 2019, 24 % en 2024 | Google, 2024 |
| Cloudflare Pingora | 70 % de processeur et 67 % de mémoire en moins qu'avec NGINX | Cloudflare, 2022 |
| Discord, service *Read States* | plus de pics de latence toutes les deux minutes | Discord, 2020 |
| uv, mesuré ici | environnement Python créé en 13 ms, contre 83 ms avec `venv` | démonstration I.2.3 |

## Plan du chapitre

1. [Les systèmes : noyaux et navigateurs](systemes/) : Android, Linux,
   Windows, Chrome et Firefox ; écrire le nouveau code en Rust plutôt que
   tout réécrire.
2. [L'infrastructure : réseau, nuage et services](infrastructure/) :
   Cloudflare, Firecracker et Discord, et la part de l'architecture dans les
   gains.
3. [Les outils du développeur](outils/) : uv, ruff et les autres ; un
   environnement Python créé six fois plus vite, mesuré.
