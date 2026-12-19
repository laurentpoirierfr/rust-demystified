#include "boutique-cpp/cpp/tarifs.h"

#include <stdexcept>

#include "boutique-cpp/src/main.rs.h"

namespace fournisseur {

Tarifs::Tarifs() : prix_{{"CAF-0042", 2100}, {"THE-0007", 2950}} {}

std::uint64_t Tarifs::prix_achat(rust::Str reference) const {
    auto trouve = prix_.find(std::string(reference));
    if (trouve == prix_.end()) {
        throw std::out_of_range("tarif inconnu : " + std::string(reference));
    }
    return trouve->second;
}

std::uint64_t Tarifs::prix_lot(rust::Str reference, std::uint32_t quantite) const {
    std::uint64_t prix = prix_achat(reference) * 2;  // prix de vente : deux fois l'achat
    return prix * quantite - remise(prix, quantite);  // remise() est la fonction Rust
}

std::unique_ptr<Tarifs> nouveaux_tarifs() { return std::make_unique<Tarifs>(); }

}  // namespace fournisseur
