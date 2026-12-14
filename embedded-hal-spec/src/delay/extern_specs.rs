use super::{DelayNsSpec, waits};
use creusot_std::prelude::*;
use embedded_hal::delay::DelayNs;

const NANOS_PER_MICRO: u32 = 1_000;
const NANOS_PER_MILLI: u32 = 1_000_000;

extern_spec! {
    mod embedded_hal {
        mod delay {
            trait DelayNs: DelayNsSpec {
                #[ensures(waits((*self).waited(), (^self).waited(), ns@))]
                fn delay_ns(&mut self, ns: u32);

                #[ensures(waits((*self).waited(), (^self).waited(), us@ * 1_000))]
                fn delay_us(&mut self, us: u32) {
                    let mut us = us;
                    const MAX_MICROS: u32 = u32::MAX / NANOS_PER_MICRO;

                    let start = snapshot!((*self).waited());
                    let us0 = snapshot!(us);
                    #[invariant((*self).waited() == *start + (us0@ - us@) * 1_000)]
                    #[variant(us@)]
                    while us > MAX_MICROS {
                        us -= MAX_MICROS;
                        self.delay_ns(MAX_MICROS * NANOS_PER_MICRO);
                    }

                    self.delay_ns(us * NANOS_PER_MICRO);
                }

                #[ensures(waits((*self).waited(), (^self).waited(), ms@ * 1_000_000))]
                fn delay_ms(&mut self, ms: u32) {
                    let mut ms = ms;
                    const MAX_MILLIS: u32 = u32::MAX / NANOS_PER_MILLI;

                    let start = snapshot!((*self).waited());
                    let ms0 = snapshot!(ms);
                    #[invariant((*self).waited() == *start + (ms0@ - ms@) * 1_000_000)]
                    #[variant(ms@)]
                    while ms > MAX_MILLIS {
                        ms -= MAX_MILLIS;
                        self.delay_ns(MAX_MILLIS * NANOS_PER_MILLI);
                    }

                    self.delay_ns(ms * NANOS_PER_MILLI);
                }
            }
        }
    }

    impl<T: DelayNsSpec + ?Sized> DelayNs for &mut T {
        #[ensures(waits((*self).waited(), (^self).waited(), ns@))]
        #[ensures(^^self == ^*self)]
        #[erasure]
        fn delay_ns(&mut self, ns: u32) {
            T::delay_ns(self, ns);
        }

        #[ensures(waits((*self).waited(), (^self).waited(), us@ * 1_000))]
        #[ensures(^^self == ^*self)]
        #[erasure]
        fn delay_us(&mut self, us: u32) {
            T::delay_us(self, us);
        }

        #[ensures(waits((*self).waited(), (^self).waited(), ms@ * 1_000_000))]
        #[ensures(^^self == ^*self)]
        #[erasure]
        fn delay_ms(&mut self, ms: u32) {
            T::delay_ms(self, ms);
        }
    }
}
