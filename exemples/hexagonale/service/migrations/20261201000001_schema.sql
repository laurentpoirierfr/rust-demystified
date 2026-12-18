create table produit (
    reference     text primary key,
    prix_centimes bigint not null check (prix_centimes > 0),
    stock         int not null check (stock >= 0)
);

create table commande (
    id     bigserial primary key,
    client text not null
);

create table ligne (
    commande_id   bigint not null references commande (id),
    reference     text not null references produit (reference),
    quantite      int not null check (quantite > 0),
    prix_centimes bigint not null,
    primary key (commande_id, reference)
);
