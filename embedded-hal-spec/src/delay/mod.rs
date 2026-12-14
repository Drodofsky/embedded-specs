use creusot_std::prelude::*;
use embedded_hal::delay::DelayNs;

#[cfg(creusot)]
mod extern_specs;
#[cfg(test)]
mod tests;

pub trait DelayNsSpec: DelayNs {
    #[logic]
    fn waited(self) -> Int;
}

#[logic(open)]
pub fn waits(before: Int, after: Int, ns: Int) -> bool {
    pearlite! { after == before + ns }
}

impl<T: DelayNsSpec + ?Sized> DelayNsSpec for &mut T {
    #[logic(open)]
    fn waited(self) -> Int {
        pearlite! { (*self).waited() }
    }
}
