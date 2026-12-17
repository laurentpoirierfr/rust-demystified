#include "taxes.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const struct {
    const char *pays;
    int32_t pour_mille;
} TAUX[] = {
    {"FR", 200}, {"DE", 190}, {"BE", 210}, {"LU", 170}, {"CH", 81},
};

int32_t taxes_taux(const char *pays) {
    for (size_t i = 0; i < sizeof TAUX / sizeof TAUX[0]; i++) {
        if (strcmp(TAUX[i].pays, pays) == 0) {
            return TAUX[i].pour_mille;
        }
    }
    return -1;
}

int taxes_facturer(const char *pays, uint32_t ht, Facture *facture) {
    int32_t taux = taxes_taux(pays);
    if (taux < 0) {
        return -1;
    }
    facture->ht = ht;
    facture->tva = (uint32_t)(((uint64_t)ht * (uint32_t)taux + 500) / 1000);
    facture->ttc = facture->ht + facture->tva;
    return 0;
}

uint64_t taxes_total_tva(const uint32_t *montants, size_t n, int32_t taux) {
    uint64_t total = 0;
    for (size_t i = 0; i < n; i++) {
        total += ((uint64_t)montants[i] * (uint32_t)taux + 500) / 1000;
    }
    return total;
}

char *taxes_mention(const char *pays) {
    int32_t taux = taxes_taux(pays);
    char *mention = malloc(64);
    if (mention == NULL) {
        return NULL;
    }
    snprintf(mention, 64, "TVA %s %d,%d %%", pays, taux / 10, taux % 10);
    return mention;
}

void taxes_liberer(char *mention) { free(mention); }
