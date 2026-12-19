//! Le module Python `boutique_rs` : les règles de prix de la boutique,
//! appelées depuis Python comme des fonctions et des classes ordinaires.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyList, PyString};

/// La remise, en centimes, pour une quantité d'un produit.
#[pyfunction]
fn remise(prix_centimes: u64, quantite: u32) -> u64 {
    boutique_tarif::remise(prix_centimes, quantite)
}

/// Vrai si la référence a la forme CAF-0042.
#[pyfunction]
fn reference_valide(reference: &str) -> bool {
    boutique_tarif::reference_valide(reference)
}

/// Le nombre de références valides d'une liste, en un seul appel : la liste
/// est d'abord copiée en `Vec<String>`, puis le verrou global de Python est
/// relâché pendant le calcul.
#[pyfunction]
fn compter_valides(py: Python<'_>, references: Vec<String>) -> usize {
    py.detach(|| {
        references
            .iter()
            .filter(|r| boutique_tarif::reference_valide(r))
            .count()
    })
}

/// La même chose, en lisant les chaînes Python sans les copier.
#[pyfunction]
fn compter_valides_sans_copie(references: &Bound<'_, PyList>) -> PyResult<usize> {
    let mut n = 0;
    for r in references.iter() {
        if boutique_tarif::reference_valide(r.cast::<PyString>()?.to_str()?) {
            n += 1;
        }
    }
    Ok(n)
}

/// Un panier de la boutique.
#[pyclass]
#[derive(Default)]
struct Panier(boutique_tarif::Panier);

#[pymethods]
impl Panier {
    #[new]
    fn new() -> Self {
        Panier::default()
    }

    /// Ajoute une ligne ; une référence invalide lève ValueError.
    fn ajouter(&mut self, reference: &str, prix_centimes: u64, quantite: u32) -> PyResult<()> {
        self.0
            .ajouter(reference, prix_centimes, quantite)
            .map_err(|e| PyValueError::new_err(e.to_string()))
    }

    /// Le total, remise comprise, en centimes.
    #[getter]
    fn total(&self) -> u64 {
        self.0.total_centimes()
    }
}

#[pymodule]
fn boutique_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(remise, m)?)?;
    m.add_function(wrap_pyfunction!(reference_valide, m)?)?;
    m.add_function(wrap_pyfunction!(compter_valides, m)?)?;
    m.add_function(wrap_pyfunction!(compter_valides_sans_copie, m)?)?;
    m.add_class::<Panier>()?;
    Ok(())
}
