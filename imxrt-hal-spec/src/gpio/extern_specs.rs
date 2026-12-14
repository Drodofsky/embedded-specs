use super::port_instance;
use creusot_std::prelude::*;
use imxrt_hal::gpio::{Input, Output, PinPortIncompatibleError, Port};
use imxrt_hal::iomuxc;
use imxrt_ral as ral;

extern_spec! {
    impl Port {
        #[ensures(port_instance(result) == N@)]
        fn new<const N: u8>(gpio: ral::gpio::Instance<N>) -> Port;

        #[ensures(^self == *self)]
        #[ensures(match result {
            Ok(_) => port_instance(*self) == N@,
            Err(_) => port_instance(*self) != N@,
        })]
        fn output<P, const N: u8>(&mut self, pin: P) -> Result<Output, PinPortIncompatibleError<P>>
        where
            P: iomuxc::gpio::Pin<N>;

        #[ensures(^self == *self)]
        #[ensures(match result {
            Ok(_) => port_instance(*self) == N@,
            Err(_) => port_instance(*self) != N@,
        })]
        fn input<P, const N: u8>(&mut self, pin: P) -> Result<Input, PinPortIncompatibleError<P>>
        where
            P: iomuxc::gpio::Pin<N>;
    }

    impl Output {
        fn set(&self);
        fn clear(&self);
    }
}
