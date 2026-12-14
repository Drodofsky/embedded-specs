use embedded_hal::delay::DelayNs;

struct Counter(u64);

impl DelayNs for Counter {
    fn delay_ns(&mut self, ns: u32) {
        self.0 += u64::from(ns);
    }
}

const MAX_MICROS: u32 = u32::MAX / 1_000;
const MAX_MILLIS: u32 = u32::MAX / 1_000_000;

#[test]
fn delay_us_waits_us_times_1000() {
    for us in [
        0,
        1,
        MAX_MICROS,
        MAX_MICROS + 1,
        2 * MAX_MICROS + 1,
        u32::MAX,
    ] {
        let mut delay = Counter(0);
        delay.delay_us(us);
        assert_eq!(delay.0, u64::from(us) * 1_000);
    }
}

#[test]
fn delay_ms_waits_ms_times_1000000() {
    for ms in [
        0,
        1,
        MAX_MILLIS,
        MAX_MILLIS + 1,
        2 * MAX_MILLIS + 1,
        u32::MAX,
    ] {
        let mut delay = Counter(0);
        delay.delay_ms(ms);
        assert_eq!(delay.0, u64::from(ms) * 1_000_000);
    }
}
