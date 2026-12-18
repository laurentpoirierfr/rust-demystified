//! Les règles du domaine, testées avec des faux écrits à la main : ni base,
//! ni réseau, ni exécuteur asynchrone.

use hexa_domaine::*;
use std::collections::HashMap;
use std::future::Future;
use std::sync::Mutex;
use std::task::{Context, Poll, Waker};

/// Exécute un futur qui ne attend jamais rien : les faux répondent tout de suite.
fn bloquer<F: Future>(f: F) -> F::Output {
    let mut f = std::pin::pin!(f);
    match f.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("un faux a attendu"),
    }
}

#[derive(Default)]
struct Faux {
    stock: Mutex<HashMap<String, (u64, u32)>>,
    journal: Mutex<Vec<String>>,
    en_panne: bool,
}

impl Faux {
    fn avec(produits: &[(&str, u64, u32)]) -> Self {
        let f = Faux::default();
        for &(r, p, s) in produits {
            f.stock.lock().unwrap().insert(r.to_string(), (p, s));
        }
        f
    }
    fn note(&self, s: String) {
        self.journal.lock().unwrap().push(s);
    }
    fn journal(&self) -> Vec<String> {
        self.journal.lock().unwrap().clone()
    }
}

impl Catalogue for &Faux {
    async fn prix_et_stock(&self, r: &str) -> Result<Option<(u64, u32)>, ErreurInfra> {
        if self.en_panne {
            return Err(ErreurInfra("catalogue injoignable".into()));
        }
        Ok(self.stock.lock().unwrap().get(r).copied())
    }
    async fn reserver(&self, r: &str, q: u32) -> Result<bool, ErreurInfra> {
        let mut stock = self.stock.lock().unwrap();
        let ligne = stock.get_mut(r).unwrap();
        let ok = ligne.1 >= q;
        if ok {
            ligne.1 -= q;
        }
        drop(stock);
        self.note(format!("reserver {r} {q} : {ok}"));
        Ok(ok)
    }
    async fn liberer(&self, r: &str, q: u32) -> Result<(), ErreurInfra> {
        self.stock.lock().unwrap().get_mut(r).unwrap().1 += q;
        self.note(format!("liberer {r} {q}"));
        Ok(())
    }
}

impl Commandes for &Faux {
    async fn enregistrer(&self, c: &Commande) -> Result<u64, ErreurInfra> {
        self.note(format!("enregistrer {} lignes", c.lignes.len()));
        Ok(1042)
    }
}

impl Notifications for &Faux {
    async fn confirmer(&self, client: &str, numero: u64, total: u64) -> Result<(), ErreurInfra> {
        self.note(format!("confirmer {client} {numero} {total}"));
        Ok(())
    }
}

fn cas(f: &Faux) -> PasserCommande<&Faux, &Faux, &Faux> {
    PasserCommande {
        catalogue: f,
        commandes: f,
        notifications: f,
    }
}

#[test]
fn une_commande_vide_est_refusee() {
    let f = Faux::default();
    assert_eq!(
        bloquer(cas(&f).executer("alice", &[])),
        Err(ErreurCommande::Vide)
    );
}

#[test]
fn une_quantite_nulle_est_refusee() {
    let f = Faux::avec(&[("CAF-0042", 3490, 1)]);
    let r = bloquer(cas(&f).executer("alice", &[("CAF-0042", 0)]));
    assert_eq!(r, Err(ErreurCommande::QuantiteNulle("CAF-0042".into())));
}

#[test]
fn un_produit_inconnu_est_refuse() {
    let f = Faux::avec(&[]);
    let r = bloquer(cas(&f).executer("alice", &[("THE-0001", 1)]));
    assert_eq!(r, Err(ErreurCommande::ProduitInconnu("THE-0001".into())));
}

#[test]
fn une_commande_acceptee_est_enregistree_puis_confirmee() {
    let f = Faux::avec(&[("CAF-0042", 3490, 1), ("FIL-0007", 200, 500)]);
    let c = bloquer(cas(&f).executer("alice", &[("CAF-0042", 1), ("FIL-0007", 10)])).unwrap();
    assert_eq!((c.numero, c.total_centimes()), (Some(1042), 5490));
    assert_eq!(
        f.journal(),
        [
            "reserver CAF-0042 1 : true",
            "reserver FIL-0007 10 : true",
            "enregistrer 2 lignes",
            "confirmer alice 1042 5490"
        ]
    );
}

#[test]
fn un_stock_insuffisant_rend_les_lignes_deja_reservees() {
    let f = Faux::avec(&[("FIL-0007", 200, 500), ("CAF-0042", 3490, 1)]);
    let r = bloquer(cas(&f).executer("bruno", &[("FIL-0007", 10), ("CAF-0042", 2)]));
    assert_eq!(
        r,
        Err(ErreurCommande::StockInsuffisant {
            reference: "CAF-0042".into(),
            demande: 2,
            disponible: 1
        })
    );
    assert_eq!(
        f.journal(),
        [
            "reserver FIL-0007 10 : true",
            "reserver CAF-0042 2 : false",
            "liberer FIL-0007 10"
        ]
    );
    assert_eq!(f.stock.lock().unwrap()["FIL-0007"].1, 500);
}

#[test]
fn une_panne_remonte_sans_etre_confondue_avec_une_regle() {
    let f = Faux {
        en_panne: true,
        ..Faux::default()
    };
    let r = bloquer(cas(&f).executer("alice", &[("CAF-0042", 1)]));
    assert_eq!(
        r,
        Err(ErreurCommande::Infrastructure(ErreurInfra(
            "catalogue injoignable".into()
        )))
    );
}
