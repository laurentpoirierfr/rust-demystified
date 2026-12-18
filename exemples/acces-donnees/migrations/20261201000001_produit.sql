-- Le catalogue.
create table produit (
    id            bigserial primary key,
    reference     text not null unique,
    nom           text not null,
    prix_centimes bigint not null check (prix_centimes > 0),
    stock         int not null default 0 check (stock >= 0)
);
