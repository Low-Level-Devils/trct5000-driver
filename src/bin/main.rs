#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::main;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull};
use log::{error, info};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    // generator version: 1.2.0

    esp_println::logger::init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let trct5000_config = InputConfig::default().with_pull(Pull::Down);
    let trct5000 = Input::new(peripherals.GPIO2, trct5000_config);

    let led_config = OutputConfig::default();
    let mut led = Output::new(peripherals.GPIO4, Level::Low, led_config);

    let delay = Delay::new();

    loop {
        let line_found = trct5000.is_high();

        if line_found {
            info!("I see a line!");
            led.set_high();
        } else if !line_found {
            info!("I don't see a line :(");
            led.set_low();
        } else {
            error!("Theres something fishy going on");
        }

        delay.delay_millis(100);
        
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.0.0/examples
}
