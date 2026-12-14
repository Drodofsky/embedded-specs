use creusot_std::prelude::*;
use imxrt_hal::iomuxc::pads::Pads;
use imxrt_ral::iomuxc::IOMUXC;

extern_spec! {
    mod imxrt_hal {
        mod iomuxc {
            fn into_pads(iomuxc: IOMUXC) -> Pads;
        }
    }
}
