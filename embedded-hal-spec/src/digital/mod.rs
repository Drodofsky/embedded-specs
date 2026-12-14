use creusot_std::prelude::*;
use embedded_hal::digital::OutputPin;
#[cfg_attr(not(creusot), allow(unused_imports))]
use embedded_hal::digital::PinState;

#[cfg(creusot)]
mod extern_specs;

pub trait OutputPinSpec: OutputPin {
    #[logic]
    fn output_state(self) -> PinState;
}

#[logic(open)]
pub fn drives<E>(res: Result<(), E>, after: PinState, target: PinState) -> bool {
    pearlite! {
        match res {
            Ok(_) => after == target,
            Err(_) => true,
        }
    }
}

impl<T: OutputPinSpec + ?Sized> OutputPinSpec for &mut T {
    #[logic(open)]
    fn output_state(self) -> PinState {
        pearlite! { (*self).output_state() }
    }
}
