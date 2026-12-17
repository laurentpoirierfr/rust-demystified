//! Dix cas de remise, une fonction de test chacun, générées par une macro.

use macros::{cas_de_remise, remise};

cas_de_remise! { remise;
    aucun_article: (0, 0) => 0,
    un_article: (3490, 1) => 0,
    neuf_articles: (10_000, 9) => 0,
    dix_articles: (10_000, 10) => 500,
    onze_articles: (10_000, 11) => 500,
    quarante_neuf: (10_000, 49) => 500,
    cinquante: (10_000, 50) => 1000,
    cent: (10_000, 100) => 1000,
    arrondi_bas: (199, 10) => 9,
    grand_panier: (1_000_000, 60) => 100_000,
}
