//! Les règles de promotion de la boutique, écrites une fois et exécutées
//! dans un module WebAssembly. Le module n'a accès à rien : ni fichiers, ni
//! réseau, ni horloge. Il reçoit des nombres, il rend un nombre.
// Le module autonome (fonctionnalité « module ») se passe de la bibliothèque
// standard ; utilisée comme crate ordinaire, la règle garde std.
#![cfg_attr(feature = "module", no_std)]

#[cfg(feature = "module")]
extern crate alloc;

/// Un allocateur minimal pour le module : la mémoire n'est jamais rendue, ce
/// qui suffit à un appel court.
#[cfg(all(feature = "module", target_arch = "wasm32"))]
mod allocateur {
    use core::alloc::{GlobalAlloc, Layout};
    use core::cell::UnsafeCell;

    struct Bosse(UnsafeCell<usize>);
    unsafe impl Sync for Bosse {}

    unsafe impl GlobalAlloc for Bosse {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            let page = 65536;
            let suivant = unsafe { &mut *self.0.get() };
            if *suivant == 0 {
                *suivant = core::arch::wasm32::memory_size(0) * page;
            }
            let debut = (*suivant + l.align() - 1) & !(l.align() - 1);
            let fin = debut + l.size();
            let manque = fin.saturating_sub(core::arch::wasm32::memory_size(0) * page);
            if manque > 0 && core::arch::wasm32::memory_grow(0, manque.div_ceil(page)) == usize::MAX
            {
                return core::ptr::null_mut();
            }
            *suivant = fin;
            debut as *mut u8
        }
        unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
    }

    #[global_allocator]
    static ALLOCATEUR: Bosse = Bosse(UnsafeCell::new(0));

    #[panic_handler]
    fn panique(_: &core::panic::PanicInfo) -> ! {
        core::arch::wasm32::unreachable()
    }
}

/// 10 % de remise à partir de 10 articles, 15 % à partir de 50.
pub fn remise(prix_centimes: u64, quantite: u32) -> u64 {
    let total = prix_centimes * quantite as u64;
    match quantite {
        0..10 => 0,
        10..50 => total / 10,
        _ => total * 15 / 100,
    }
}

/// Les fonctions exportées par le module autonome.
#[cfg(feature = "module")]
mod exports {
    use super::remise;
    use alloc::vec::Vec;

    /// La règle, exportée par le module.
    #[unsafe(no_mangle)]
    pub extern "C" fn remise_volume(prix_centimes: u64, quantite: u32) -> u64 {
        remise(prix_centimes, quantite)
    }

    /// Une règle boguée : elle ne rend jamais la main.
    #[allow(clippy::while_immutable_condition)]
    #[unsafe(no_mangle)]
    pub extern "C" fn remise_boucle(prix_centimes: u64, quantite: u32) -> u64 {
        let mut n = prix_centimes;
        while quantite > 0 {
            n = n.wrapping_mul(31).wrapping_add(1);
        }
        n
    }

    /// Une règle qui veut 1 Go de mémoire.
    #[unsafe(no_mangle)]
    pub extern "C" fn remise_memoire(prix_centimes: u64, _quantite: u32) -> u64 {
        let tampon: Vec<u8> = Vec::with_capacity(1 << 30);
        prix_centimes + tampon.capacity() as u64
    }

    /// Une règle qui panique : division par zéro.
    #[allow(clippy::eq_op)]
    #[unsafe(no_mangle)]
    pub extern "C" fn remise_panique(prix_centimes: u64, quantite: u32) -> u64 {
        prix_centimes / (quantite as u64 - quantite as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::remise;

    #[test]
    fn paliers() {
        assert_eq!(remise(1000, 9), 0);
        assert_eq!(remise(1000, 10), 1000);
        assert_eq!(remise(1000, 50), 7500);
    }
}
