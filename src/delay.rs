#[link(wasm_import_module = "wasi:delay")]
unsafe extern "C" {
    fn delay_ns(ns: i32) -> i32;
}

pub struct Delay;

impl embedded_hal::delay::DelayNs for Delay {
    fn delay_ns(&mut self, ns: u32) {
        unsafe { delay_ns(ns as i32) };
    }
}
