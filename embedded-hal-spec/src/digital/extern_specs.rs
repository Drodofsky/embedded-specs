use super::{InputPinSpec, OutputPinSpec, drives, pin_state, queried, reports, toggled};
use creusot_std::prelude::*;
use embedded_hal::digital::{Error, ErrorKind, InputPin, OutputPin, PinState, StatefulOutputPin};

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

            trait StatefulOutputPin: OutputPinSpec {
                #[ensures(queried(result, (*self).output_state(), (^self).output_state(), PinState::High))]
                fn is_set_high(&mut self) -> Result<bool, Self::Error>;

                #[ensures(queried(result, (*self).output_state(), (^self).output_state(), PinState::Low))]
                fn is_set_low(&mut self) -> Result<bool, Self::Error>;

                #[ensures(toggled(result, (*self).output_state(), (^self).output_state()))]
                #[erasure]
                fn toggle(&mut self) -> Result<(), Self::Error> {
                    let was_low: bool = self.is_set_low()?;
                    self.set_state(PinState::from(was_low))
                }
            }

            trait InputPin: InputPinSpec {
                #[ensures(reports(result, (^self).input_state(), PinState::High))]
                fn is_high(&mut self) -> Result<bool, Self::Error>;

                #[ensures(reports(result, (^self).input_state(), PinState::Low))]
                fn is_low(&mut self) -> Result<bool, Self::Error>;
            }

            trait Error {
                fn kind(&self) -> ErrorKind;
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

    impl<T: OutputPinSpec + StatefulOutputPin + ?Sized> StatefulOutputPin for &mut T {
        #[ensures(queried(result, (*self).output_state(), (^self).output_state(), PinState::High))]
        #[ensures(^^self == ^*self)]
        #[erasure]
        fn is_set_high(&mut self) -> Result<bool, T::Error> {
            T::is_set_high(self)
        }

        #[ensures(queried(result, (*self).output_state(), (^self).output_state(), PinState::Low))]
        #[ensures(^^self == ^*self)]
        #[erasure]
        fn is_set_low(&mut self) -> Result<bool, T::Error> {
            T::is_set_low(self)
        }

        #[ensures(toggled(result, (*self).output_state(), (^self).output_state()))]
        #[ensures(^^self == ^*self)]
        #[erasure]
        fn toggle(&mut self) -> Result<(), T::Error> {
            T::toggle(self)
        }
    }

    impl<T: InputPinSpec + ?Sized> InputPin for &mut T {
        #[ensures(reports(result, (^self).input_state(), PinState::High))]
        #[ensures(^^self == ^*self)]
        #[erasure]
        fn is_high(&mut self) -> Result<bool, T::Error> {
            T::is_high(self)
        }

        #[ensures(reports(result, (^self).input_state(), PinState::Low))]
        #[ensures(^^self == ^*self)]
        #[erasure]
        fn is_low(&mut self) -> Result<bool, T::Error> {
            T::is_low(self)
        }
    }

    impl From<bool> for PinState {
        #[ensures(result == pin_state(value))]
        #[erasure]
        fn from(value: bool) -> PinState {
            match value {
                false => PinState::Low,
                true => PinState::High,
            }
        }
    }

    impl From<PinState> for bool {
        #[ensures(result == (value == PinState::High))]
        #[erasure]
        fn from(value: PinState) -> bool {
            match value {
                PinState::Low => false,
                PinState::High => true,
            }
        }
    }

    impl core::ops::Not for PinState {
        #[ensures(result != self)]
        #[erasure]
        fn not(self) -> PinState {
            match self {
                PinState::High => PinState::Low,
                PinState::Low => PinState::High,
            }
        }
    }

    impl Error for ErrorKind {
        #[ensures(result == *self)]
        #[erasure]
        fn kind(&self) -> ErrorKind {
            *self
        }
    }

    impl Error for core::convert::Infallible {
        #[erasure]
        fn kind(&self) -> ErrorKind {
            match *self {}
        }
    }
}
