use creusot_std::prelude::*;
use imxrt_hal::ccm::clock_gate::{Locator, Setting};
use imxrt_ral as ral;
use imxrt_ral::ccm::CCM;

extern_spec! {
    mod imxrt_hal {
        mod ccm {
            mod clock_gate {
                #[requires(N@ <= 5)]
                fn gpio<const N: u8>() -> Locator
                where
                    ral::gpio::Instance<N>: ral::Valid;
            }
        }
    }

    impl Locator {
        fn set(&self, ccm: &mut CCM, setting: Setting);
    }
}
