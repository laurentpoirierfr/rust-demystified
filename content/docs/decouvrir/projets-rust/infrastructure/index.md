---
title: "I.2.2 L'infrastructure : réseau, nuage et services"
weight: 2
---

# I.2.2 L'infrastructure : réseau, nuage et services

## Cloudflare : un proxy pour un millier de milliards de requêtes

Avant d'atteindre les serveurs de la boutique, la requête de la cliente passe
souvent par un réseau de diffusion comme Cloudflare. Pendant des années, ce
réseau reposait sur NGINX, écrit en C. Cloudflare l'a remplacé par
**Pingora**, son propre proxy, écrit en Rust
([Cloudflare, septembre
2022](https://blog.cloudflare.com/how-we-built-pingora-the-proxy-that-connects-cloudflare-to-the-internet/)) :

| Mesure | Résultat publié |
|---|---|
| Trafic servi | plus de mille milliards de requêtes par jour |
| Processeur, à trafic égal | environ 70 % de moins que l'ancien service |
| Mémoire, à trafic égal | environ 67 % de moins |
| Réutilisation des connexions, pour un gros client | de 87,1 % à 99,92 % |

> [!NOTE]
> Ces gains ne viennent pas que du langage. NGINX lance plusieurs processus,
> et une connexion vers un serveur d'origine ne peut servir qu'au processus
> qui l'a ouverte. Pingora répartit le travail entre des fils d'exécution qui
> partagent leurs connexions : c'est ce qui fait passer la réutilisation de
> 87,1 % à 99,92 %. Rust a rendu ce partage entre fils praticable sans
> corrompre la mémoire, mais c'est d'abord un changement d'architecture.

Cloudflare a publié Pingora en logiciel libre en 2024.

## Firecracker : une machine virtuelle par fonction

Une fois la commande payée, une fonction sans serveur envoie l'e-mail de
confirmation. Sur AWS Lambda, chaque fonction tourne dans une petite machine
virtuelle créée par **Firecracker**, un moniteur de machines virtuelles écrit
en Rust par AWS. Il a été conçu pour Lambda et Fargate, et publié en logiciel
libre en 2018 ([site du projet](https://firecracker-microvm.github.io/)) :

- démarrage d'une machine virtuelle en moins de 125 ms ;
- moins de 5 Mio de mémoire en plus par machine ;
- plus de 15 000 milliards d'invocations Lambda par mois.

Un moniteur de machines virtuelles est le dernier rempart entre les clients
d'un même serveur : une erreur mémoire y permettrait à une fonction de lire
celles des autres. Firecracker est volontairement minimal. Il émule très peu
de périphériques, pour réduire ce qu'il faut protéger.

## Discord : le ramasse-miettes toutes les deux minutes

En février 2020, Discord a raconté le passage d'un de ses services de Go à
Rust ([Discord, 2020](https://discord.com/blog/why-discord-is-switching-from-go-to-rust)).
Le service *Read States* retient, pour chaque utilisateur et chaque canal,
les messages déjà lus. Il est appelé à chaque connexion, à chaque message
envoyé et à chaque message lu. Il garde des millions d'entrées dans un cache
en mémoire.

En Go, la latence moyenne était bonne, mais un pic revenait environ toutes
les deux minutes. La cause était le ramasse-miettes. Go en force un passage
toutes les deux minutes au moins, et ce passage devait parcourir tout le
cache. La version Rust n'a plus eu de pics. Elle a battu la version Go en
latence, en processeur et en mémoire, et Discord a pu agrandir le cache à
8 millions d'entrées.

> [!WARNING]
> Ce cas est souvent cité comme une preuve que Rust est plus rapide que Go.
> Il dit quelque chose de plus précis. Un ramasse-miettes coûte cher quand le
> tas est gros et vit longtemps, comme un grand cache en mémoire. Le Go de
> 2020 n'est pas celui d'aujourd'hui, et la plupart des services n'ont pas ce
> profil. Le [chapitre I.3](../../go-et-rust/mesure/) compare les deux
> langages sur une même mesure.

## Et les données

D'autres projets d'infrastructure sont écrits en Rust dès l'origine, parce
qu'ils manipulent beaucoup de mémoire sans vouloir de pause :

| Projet | Ce que c'est |
|---|---|
| TiKV | base clé-valeur distribuée et transactionnelle, sous TiDB |
| Qdrant | base de vecteurs, pour la recherche par similarité |
| InfluxDB 3 | base de séries temporelles, réécrite en Rust |
| Deno | environnement d'exécution JavaScript et TypeScript |
| Tokio | l'exécuteur asynchrone sur lequel reposent la plupart de ces projets (chapitre III.5) |

La [page suivante](../outils/) revient sur le poste du développeur, où
l'effet de Rust se voit le plus directement.
