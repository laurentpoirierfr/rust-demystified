/* Une bibliothèque de taxes, écrite en C, comme celle d'un ancien système. */
#ifndef TAXES_H
#define TAXES_H

#include <stdint.h>
#include <stddef.h>

typedef struct {
    uint32_t ht;
    uint32_t tva;
    uint32_t ttc;
} Facture;

/* Le taux de TVA d'un pays, en pour mille ; -1 si le pays est inconnu. */
int32_t taxes_taux(const char *pays);

/* Remplit *facture ; rend 0, ou -1 si le pays est inconnu. */
int taxes_facturer(const char *pays, uint32_t ht, Facture *facture);

/* Additionne la TVA de n montants. */
uint64_t taxes_total_tva(const uint32_t *montants, size_t n, int32_t taux);

/* Rend une mention légale allouée par malloc : à rendre par taxes_liberer. */
char *taxes_mention(const char *pays);
void taxes_liberer(char *mention);

#endif
