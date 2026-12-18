-- Les commandes et leurs lignes ; le prix est recopié dans la ligne au moment
-- de la commande, pour qu'un changement de tarif ne modifie pas le passé.
create table commande (
    id       bigserial primary key,
    client   text not null,
    creee_le timestamptz not null default now()
);

create table ligne (
    commande_id   bigint not null references commande (id),
    produit_id    bigint not null references produit (id),
    quantite      int not null check (quantite > 0),
    prix_centimes bigint not null,
    primary key (commande_id, produit_id)
);
