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

                #[ensures(drives(result, (^self).output_state(), state))]
                #[erasure]
                fn set_state(&mut self, state: PinState) -> Result<(), Self::Error> {
                    match state {
                        PinState::Low => self.set_low(),
                        PinState::High => self.set_high(),
                    }
                }
            }
        }
    }

    impl<T: OutputPinSpec + ?Sized> OutputPin for &mut T {
        #[ensures(drives(result, (^self).output_state(), PinState::Low))]
        #[ensures(^^self == ^*self)]
        #[erasure]
        fn set_low(&mut self) -> Result<(), T::Error> {
            T::set_low(self)
        }

        #[ensures(drives(result, (^self).output_state(), PinState::High))]
        #[ensures(^^self == ^*self)]
        #[erasure]
        fn set_high(&mut self) -> Result<(), T::Error> {
            T::set_high(self)
        }

        #[ensures(drives(result, (^self).output_state(), state))]
        #[ensures(^^self == ^*self)]
        #[erasure]
        fn set_state(&mut self, state: PinState) -> Result<(), T::Error> {
            T::set_state(self, state)
        }
    }
}
