//! Un abonné de test qui écrit dans un tampon, pour lire les traces émises.

use std::io;
use std::sync::{Arc, Mutex};

use tracing_subscriber::fmt::MakeWriter;

/// Un tampon partagé où l'abonné écrit.
#[derive(Clone, Default)]
pub(crate) struct Tampon(Arc<Mutex<Vec<u8>>>);

impl Tampon {
    pub(crate) fn texte(&self) -> String {
        String::from_utf8(self.0.lock().expect("verrou empoisonné").clone()).expect("UTF-8")
    }
}

impl io::Write for Tampon {
    fn write(&mut self, octets: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .expect("verrou empoisonné")
            .extend_from_slice(octets);
        Ok(octets.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Tampon {
    type Writer = Tampon;
    fn make_writer(&'a self) -> Tampon {
        self.clone()
    }
}

/// Exécute `f` avec un abonné texte, sans heure ni couleurs, et rend ce qu'il a écrit.
pub(crate) fn en_texte(f: impl FnOnce()) -> String {
    let tampon = Tampon::default();
    let abonne = tracing_subscriber::fmt()
        .with_writer(tampon.clone())
        .without_time()
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(abonne, f);
    tampon.texte()
}

/// La même chose en JSON, un objet par ligne.
pub(crate) fn en_json(f: impl FnOnce()) -> Vec<serde_json::Value> {
    let tampon = Tampon::default();
    let abonne = tracing_subscriber::fmt()
        .json()
        .with_writer(tampon.clone())
        .without_time()
        .finish();
    tracing::subscriber::with_default(abonne, f);
    tampon
        .texte()
        .lines()
        .map(|l| serde_json::from_str(l).expect("JSON"))
        .collect()
}
