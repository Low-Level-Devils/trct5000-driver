#![no_std]

pub mod tcrt5000 {
    use esp_hal::gpio::{Input, InputPin, InputConfig, Pull};

    pub fn initialize_tcrt5000<'d, GPIO: InputPin + 'd>(gpio: GPIO) -> Input<'d> {
        let trct5000_config = InputConfig::default().with_pull(Pull::Down);
        Input::new(gpio, trct5000_config)
    }

    pub struct Tcrt5000<'d> {
        gpio: Input<'d>,
        inverted: bool,
    }

    impl <'d> Tcrt5000<'d> {
        pub fn new(gpio: Input<'d>, inverted: bool) -> Self {
            Self {
                gpio,
                inverted,
            }
        }

        //determines if sensor detects a reflection.
        //If pin hi reflection detected if low no reflection detected
        //Typically for line following a dark line is used so the line would produce
        //no reflection so inversion is used to return true value
        pub fn poll_sensor(&self) -> bool {
            self.gpio.is_high() ^ self.inverted
        }
    }
}