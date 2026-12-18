//! La balance de l'entrepôt : une tâche mesure le capteur toutes les 20 ms,
//! une autre allume la LED quand un poids stable est annoncé. Deux tâches
//! async, un seul cœur, ni système d'exploitation ni allocateur.
#![no_std]
#![no_main]

use balance::Balance;
use embassy_executor::Spawner;
use embassy_rp::adc::{Adc, Async, Channel, Config, InterruptHandler};
use embassy_rp::bind_interrupts;
use embassy_rp::gpio::{Level, Output, Pull};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::Timer;
use panic_halt as _;

bind_interrupts!(struct Irqs {
    ADC_IRQ_FIFO => InterruptHandler;
});

/// Le dernier poids stable, en grammes, d'une tâche à l'autre.
static POIDS: Signal<CriticalSectionRawMutex, u32> = Signal::new();

#[embassy_executor::task]
async fn mesurer(mut adc: Adc<'static, Async>, mut capteur: Channel<'static>) {
    let mut balance: Balance<16> = Balance::new(2000);
    let mut tare_faite = false;
    loop {
        if let Ok(brute) = adc.read(&mut capteur).await {
            balance.mesurer(brute);
        }
        if !tare_faite && balance.moyenne().is_some() {
            balance.tarer();
            tare_faite = true;
        }
        if let Some(grammes) = balance.poids_stable(8) {
            POIDS.signal(grammes);
        }
        Timer::after_millis(20).await;
    }
}

#[embassy_executor::task]
async fn afficher(mut led: Output<'static>) {
    loop {
        let grammes = POIDS.wait().await;
        led.set_level(if grammes > 0 { Level::High } else { Level::Low });
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());
    let adc = Adc::new(p.ADC, Irqs, Config::default());
    let capteur = Channel::new_pin(p.PIN_26, Pull::None);
    let led = Output::new(p.PIN_25, Level::Low);
    spawner.spawn(mesurer(adc, capteur).unwrap());
    spawner.spawn(afficher(led).unwrap());
}
