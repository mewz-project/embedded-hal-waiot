#[link(wasm_import_module = "wasi:delay")]
unsafe extern "C" {
    fn delay_ns(ns: u32) -> i32;
}

pub struct Delay;

impl Delay {
    pub fn try_delay_ns(&mut self, ns: u32) -> Result<(), crate::WaiotError> {
        let ret = unsafe { delay_ns(ns) };
        (ret == 0).then_some(()).ok_or(crate::WaiotError)
    }
}

impl embedded_hal::delay::DelayNs for Delay {
    fn delay_ns(&mut self, ns: u32) {
        let _ = self.try_delay_ns(ns);
    }
}
