#![no_std]
#![no_main]
#![deny(unsafe_code)]

#[cfg(not(feature = "stm32h562zi"))]
compile_error!("Select an STM32 chip feature, for example: --features stm32h562zi");

use defmt::{info, warn};
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_time::{Instant, Timer};
use panic_probe as _;
use stack_smasher_core::{FlightComputer, Milliseconds, SensorSample};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let _peripherals = embassy_stm32::init(Default::default());

    let mut computer = FlightComputer::default();
    computer.arm();

    info!("stack-smasher STM32 firmware scaffold initialized");

    loop {
        let now_ms = Instant::now().as_millis().min(u32::MAX as u64) as u32;
        let decision = computer.update(SensorSample::new(Milliseconds(now_ms)));

        if decision.fire_drogue {
            warn!("drogue deployment command requested without a configured pyro driver");
        }

        if decision.fire_main {
            warn!("main deployment command requested without a configured pyro driver");
        }

        Timer::after_millis(100).await;
    }
}
