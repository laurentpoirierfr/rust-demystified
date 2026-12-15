# Rust Demystified

<p align="center">
  <a href="https://laurentpoirierfr.github.io/rust-demystified/rust-demystified.pdf"><img src="static/couverture.svg" alt="Couverture du livre" width="280"></a>
</p>

Un livre en français qui présente Rust dans son ensemble : le langage, ses
outils, sa bibliothèque standard, son écosystème et son évolution au fil des
versions. Édition Rust 1.100, édition 2024.

- 🌐 [Lire en ligne](https://laurentpoirierfr.github.io/rust-demystified/)
- 📄 [Télécharger le PDF](https://laurentpoirierfr.github.io/rust-demystified/rust-demystified.pdf)

Le livre est en cours de rédaction : le plan et l'avancement sont dans
[`TODO.md`](TODO.md).

## Organisation du dépôt

| Répertoire | Rôle |
|---|---|
| `content/` | Contenu du livre ([Hugo](https://gohugo.io), thème [hugo-book](https://github.com/alex-shpak/hugo-book)) : préface, parties, chapitres, schémas et scripts de démonstration |
| `exemples/` | Programmes Rust des démonstrations, un paquet par chapitre, réunis dans un espace de travail Cargo |
| `static/couverture.svg` | Couverture, en tête du menu et du PDF |
| `pdf/`, `config/pdf/`, `layouts/home.livre.html`, `assets/styles/livre.css` | Livre PDF au rendu du site ([Paged.js](https://pagedjs.org) et Chromium) |
| `.github/workflows/` | Publication du site et du PDF sur GitHub Pages |

## Prérequis

- Rust ≥ 1.100 (`rustup`)
- Hugo extended ≥ 0.150, et Go pour les modules Hugo
- Docker ou Podman, pour construire le PDF et pour les tests avec Testcontainers

## Commandes

```sh
make            # liste des cibles
make serve      # prévisualisation sur http://localhost:1313/rust-demystified/
make verifie    # construction, liens, numérotation, licence, historique
make exemples   # cargo fmt, clippy et test sur les exemples
make pdf        # public/rust-demystified.pdf
```

## Démonstrations

Aucune pour l'instant ; chaque chapitre ajoutera la sienne ici.

## Licence

© 2026 Laurent Poirier. Le livre (textes, schémas, site, PDF) est sous licence
[CC BY-NC-ND 4.0](https://creativecommons.org/licenses/by-nc-nd/4.0/deed.fr) :
lecture et partage libres en citant l'auteur, mais **aucun usage commercial ni
version modifiée sans autorisation de l'auteur**. Le code est sous licence MIT.
Détails dans [`LICENSE.md`](LICENSE.md).
