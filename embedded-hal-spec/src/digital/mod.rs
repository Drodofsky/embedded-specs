use creusot_std::prelude::*;
#[cfg_attr(not(creusot), allow(unused_imports))]
use embedded_hal::digital::PinState;
use embedded_hal::digital::{InputPin, OutputPin};

#[cfg(creusot)]
mod extern_specs;

pub trait OutputPinSpec: OutputPin {
    #[logic]
    fn output_state(self) -> PinState;
}

pub trait InputPinSpec: InputPin {
    #[logic]
    fn input_state(self) -> PinState;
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

#[logic(open)]
pub fn queried<E>(
    res: Result<bool, E>,
    before: PinState,
    after: PinState,
    target: PinState,
) -> bool {
    pearlite! {
        match res {
            Ok(b) => b == (before == target) && after == before,
            Err(_) => true,
        }
    }
}

#[logic(open)]
pub fn toggled<E>(res: Result<(), E>, before: PinState, after: PinState) -> bool {
    pearlite! {
        match res {
            Ok(_) => after != before,
            Err(_) => true,
        }
    }
}

#[logic(open)]
pub fn reports<E>(res: Result<bool, E>, after: PinState, target: PinState) -> bool {
    pearlite! {
        match res {
            Ok(b) => b == (after == target),
            Err(_) => true,
        }
    }
}

#[logic(open)]
pub fn pin_state(high: bool) -> PinState {
    if high { PinState::High } else { PinState::Low }
}

impl<T: OutputPinSpec + ?Sized> OutputPinSpec for &mut T {
    #[logic(open)]
    fn output_state(self) -> PinState {
        pearlite! { (*self).output_state() }
    }
}

impl<T: InputPinSpec + ?Sized> InputPinSpec for &mut T {
    #[logic(open)]
    fn input_state(self) -> PinState {
        pearlite! { (*self).input_state() }
    }
}
