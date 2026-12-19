/* Un programme C qui utilise la bibliothèque Rust. */
#include <inttypes.h>
#include <stdio.h>
#include <time.h>

#include "boutique.h"

int main(void) {
    printf("   boutique_remise(3490, 10) = %" PRIu64 "\n", boutique_remise(3490, 10));
    BoutiquePanier *panier = boutique_panier_nouveau();
    printf("   ajouter CAF-0042 : %d\n", boutique_panier_ajouter(panier, "CAF-0042", 3490, 10));
    printf("   ajouter caf-42   : %d\n", boutique_panier_ajouter(panier, "caf-42", 100, 1));
    printf("   total : %" PRIu64 " centimes\n", boutique_panier_total(panier));
    boutique_panier_liberer(panier);

    enum { N = 10000000 };
    struct timespec debut, fin;
    volatile uint64_t somme = 0;
    clock_gettime(CLOCK_MONOTONIC, &debut);
    for (uint32_t i = 0; i < N; i++) {
        somme += boutique_remise(3490, i % 100);
    }
    clock_gettime(CLOCK_MONOTONIC, &fin);
    double ns = (fin.tv_sec - debut.tv_sec) * 1e9 + (fin.tv_nsec - debut.tv_nsec);
    printf("   10 millions d'appels : %.1f ns par appel\n", ns / N);
    return 0;
}
