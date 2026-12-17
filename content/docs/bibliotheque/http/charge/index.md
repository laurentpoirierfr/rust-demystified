---
title: "III.6.3 Sous charge"
weight: 3
---

# III.6.3 Sous charge

## Débit et latences

40 000 requêtes `GET /produits/1`, envoyées par 1, 8 ou 64 tâches en
parallèle, chacune attendant sa réponse avant d'envoyer la suivante
([`src/bin/charge.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/http-boutique/src/bin/charge.rs)).
Le serveur et le client partagent le processus et les 16 threads de la
machine ; le réseau est la boucle locale. Les chiffres mesurent donc la pile
logicielle, pas un réseau. Sortie du script [`demo.sh`](../catalogue/demo.sh),
deux exécutions : [`resultats.txt`](resultats.txt).

```text
== 3. sous charge
-- cargo run --release --bin charge
   concurrence   8 :  80300 requêtes/s · médiane    80 µs · p99   230 µs  ← échauffement
-- 40 000 GET /produits/1, un client partagé, serveur et client dans le même processus
   concurrence   1 :  30500 requêtes/s · médiane    30 µs · p99    60 µs
   concurrence   8 :  82900 requêtes/s · médiane    80 µs · p99   200 µs
   concurrence  64 : 165200 requêtes/s · médiane   350 µs · p99   600 µs
…
-- cargo run --release --bin charge
…
   concurrence   1 :  30700 requêtes/s · médiane    30 µs · p99    50 µs
   concurrence   8 :  85600 requêtes/s · médiane    80 µs · p99   200 µs
   concurrence  64 : 170700 requêtes/s · médiane   350 µs · p99   600 µs
```

- Une requête complète (client, HTTP/1.1, routeur, extraction, JSON, retour)
  prend **30 µs** de bout en bout.
- La concurrence multiplie le débit, jusqu'à ce que les 16 threads soient
  occupés : de 8 à 64 tâches, le débit double, la latence quadruple. Au-delà,
  on ne gagne plus rien, et chaque requête attend son tour : c'est la loi
  de Little, débit = concurrence ÷ latence (64 ÷ 350 µs ≈ 180 000/s).
- Le 99ᵉ centile reste sous la milliseconde. Un service réel ajoute la base
  de données et le réseau, qui pèsent des millisecondes : le cadre HTTP est
  rarement le goulot.

## Un client, pas un client par requête

`reqwest::Client` garde une **réserve de connexions** ouvertes vers chaque
hôte, et la réutilise. Le cloner est gratuit : c'est un `Arc`. En créer un
par requête jette cette réserve.

```text
-- 1 000 requêtes l'une après l'autre
   un client partagé         40 ms · 1 connexion(s) TCP
   un client par requête    120 ms · 1000 connexion(s) TCP
```

Mille connexions TCP au lieu d'une, et trois fois plus de temps, sur la
boucle locale. Sur un vrai réseau, chaque connexion coûte un aller-retour de
plus, et une négociation TLS de plus pour HTTPS : plusieurs millisecondes
chacune. Côté serveur, mille connexions en `TIME_WAIT` occupent des ports.
Le client se crée **une fois**, au démarrage, et se passe aux fonctions qui
en ont besoin, comme une réserve de connexions à la base.

## Ce qu'il faut retenir du chapitre

- **Les couches** : `hyper` pour le protocole, `tower` pour les
  intergiciels, `axum` pour servir, `reqwest` pour appeler, tous sur Tokio.
- **axum** : une route est une fonction ; ses extracteurs valident l'entrée
  avant l'appel (400, 422 sans une ligne de code) ; une erreur métier est
  une énumération qui implémente `IntoResponse`.
- **reqwest** : un délai sur chaque appel ; réessayer les 5xx et les
  délais, jamais les 4xx, avec une attente croissante.
- **Un délai dépassé n'est pas un échec** : sans clé d'idempotence, trois
  tentatives ont fait trois débits ; avec, un seul.
- **Un client qui raccroche annule le gestionnaire** au prochain `.await` :
  ce qui doit aller au bout va dans une tâche.
- **30 µs par requête** de bout en bout ; 165 000 requêtes/s à 64 en
  parallèle, sur la boucle locale.
- **Un seul `Client` par programme** : un client par requête a ouvert 1 000
  connexions au lieu d'une.
