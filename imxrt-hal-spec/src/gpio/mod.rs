use creusot_std::prelude::*;
#[cfg_attr(not(creusot), allow(unused_imports))]
use imxrt_hal::gpio::Port;

#[cfg(creusot)]
mod extern_specs;

#[logic(opaque)]
#[allow(unused_variables)]
pub fn port_instance(port: Port) -> Int {
    dead
}
