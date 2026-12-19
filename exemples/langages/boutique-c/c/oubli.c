/* Le même programme, qui oublie de libérer le panier. */
#include <inttypes.h>
#include <stdio.h>

#include "boutique.h"

int main(void) {
    BoutiquePanier *panier = boutique_panier_nouveau();
    boutique_panier_ajouter(panier, "CAF-0042", 3490, 10);
    printf("   total : %" PRIu64 " centimes\n", boutique_panier_total(panier));
    return 0;
}
