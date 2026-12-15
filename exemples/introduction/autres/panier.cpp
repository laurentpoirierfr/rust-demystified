// Le même panier en C++ : une référence sur la première ligne, puis le
// panier grandit. Le programme compile ; l'écriture finale vise une mémoire
// déjà libérée (comportement indéfini).
#include <cstdio>
#include <string>
#include <vector>

struct Ligne {
    std::string produit;
    int quantite;
};

int main() {
    std::vector<Ligne> panier;
    panier.reserve(1);
    panier.push_back({"Moulin à café", 1});
    Ligne& premiere = panier[0];      // référence dans le tableau
    panier.push_back({"Filtre", 2});  // capacité dépassée : réallocation
    premiere.quantite = 3;            // écrit dans l'ancien tableau, libéré
    std::printf("%s : %d\n", panier[0].produit.c_str(), panier[0].quantite);
}
