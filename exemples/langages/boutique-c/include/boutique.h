#ifndef BOUTIQUE_H
#define BOUTIQUE_H

/* Généré par cbindgen depuis src/lib.rs : ne pas modifier. */

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

// Un panier, opaque pour C.
typedef struct BoutiquePanier BoutiquePanier;

// La remise, en centimes : 10 % à partir de 10 articles, 15 % à partir de 50.
uint64_t boutique_remise(uint64_t prix_centimes, uint32_t quantite);

// Crée un panier vide, à libérer par boutique_panier_liberer.
struct BoutiquePanier *boutique_panier_nouveau(void);

// Ajoute une ligne. Rend 0, ou -1 si la référence est invalide.
//
// # Safety
// `panier` vient de boutique_panier_nouveau ; `reference` est une chaîne C
// terminée par un zéro.
int32_t boutique_panier_ajouter(struct BoutiquePanier *panier,
                                const char *reference,
                                uint64_t prix_centimes,
                                uint32_t quantite);

// Le total du panier, remise comprise, en centimes.
//
// # Safety
// `panier` vient de boutique_panier_nouveau.
uint64_t boutique_panier_total(const struct BoutiquePanier *panier);

// Libère un panier. NULL est accepté.
//
// # Safety
// `panier` vient de boutique_panier_nouveau, et n'est plus utilisé ensuite.
void boutique_panier_liberer(struct BoutiquePanier *panier);

#endif  /* BOUTIQUE_H */
