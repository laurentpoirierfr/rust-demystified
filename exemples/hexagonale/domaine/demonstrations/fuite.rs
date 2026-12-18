// Refusé : le domaine n'a pas sqlx dans ses dépendances.
use sqlx::PgPool;

pub fn compter(_base: &PgPool) {}

fn main() {}
