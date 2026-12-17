//! Instant pour mesurer, SystemTime pour dater.

use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn main() {
    let debut = Instant::now();
    thread::sleep(Duration::from_millis(50));
    let ecoule = debut.elapsed();
    println!(
        "-- Instant : sleep(50 ms) a duré {} ms (≥ 50 : {})",
        ecoule.as_millis(),
        ecoule >= Duration::from_millis(50)
    );

    let maintenant = SystemTime::now();
    let depuis_epoque = maintenant.duration_since(UNIX_EPOCH).unwrap();
    println!(
        "-- SystemTime : {} s depuis le 1er janvier 1970 (UTC) : un nombre, pas une date",
        if depuis_epoque.as_secs() > 1_700_000_000 {
            "plus de 1 700 000 000"
        } else {
            "moins de 1 700 000 000"
        }
    );
    let futur = maintenant + Duration::from_secs(60);
    println!(
        "   maintenant.duration_since(dans une minute) = {:?}",
        maintenant.duration_since(futur).map_err(|e| e.duration())
    );

    let d = Duration::from_millis(1_500);
    println!(
        "-- Duration : {d:?} = {} s + {} ns",
        d.as_secs(),
        d.subsec_nanos()
    );
    println!(
        "   {:?} × 3 = {:?} ; {:?} - {:?} = {:?}",
        d,
        d * 3,
        d,
        Duration::from_secs(2),
        d.checked_sub(Duration::from_secs(2))
    );
    println!(
        "   Duration::from_secs_f64(0.1 + 0.2) = {:?}",
        Duration::from_secs_f64(0.1 + 0.2)
    );
}
