// La bibliothèque C++ des tarifs fournisseurs, qui existait avant Rust.
#pragma once

#include <cstdint>
#include <map>
#include <memory>
#include <string>

#include "rust/cxx.h"

namespace fournisseur {

class Tarifs {
public:
    Tarifs();
    // Le prix d'achat ; lève std::out_of_range pour une référence inconnue.
    std::uint64_t prix_achat(rust::Str reference) const;
    // Le prix d'un lot au client, remise de la boutique (en Rust) comprise.
    std::uint64_t prix_lot(rust::Str reference, std::uint32_t quantite) const;

private:
    std::map<std::string, std::uint64_t> prix_;
};

std::unique_ptr<Tarifs> nouveaux_tarifs();

}  // namespace fournisseur
