use super::{OutputPinSpec, drives};
use creusot_std::prelude::*;
use embedded_hal::digital::{OutputPin, PinState};

extern_spec! {
    mod embedded_hal {
        mod digital {
            trait OutputPin: OutputPinSpec {
                #[ensures(drives(result, (^self).output_state(), PinState::Low))]
                fn set_low(&mut self) -> Result<(), Self::Error>;

                #[ensures(drives(result, (^self).output_state(), PinState::High))]
                fn set_high(&mut self) -> Result<(), Self::Error>;
            }
        }
    }
}
