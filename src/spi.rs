use crate::WaiotError;
use embedded_hal::spi::{ErrorType, Operation, SpiDevice as SpiDeviceTrait};

const DEFAULT_MAX_TRANSFER_SIZE: i32 = 4096;

#[link(wasm_import_module = "wasi:spi")]
unsafe extern "C" {
    fn spi_bus_init(host: i32, mosi_gpio: i32, miso_gpio: i32, sclk_gpio: i32, max_sz: i32) -> i32;
    fn spi_device_add(host: i32, cs_gpio: i32, mode: i32, freq_hz: i32) -> i32;
    fn spi_acquire(handle: i32) -> i32;
    fn spi_release(handle: i32) -> i32;
    fn spi_transfer(handle: i32, tx_ptr: i32, rx_ptr: i32, len: usize) -> i32;
}

#[link(wasm_import_module = "wasi:delay")]
unsafe extern "C" {
    fn delay_ns(ns: u32) -> i32;
}

pub struct SpiDevice {
    handle: i32,
}

impl SpiDevice {
    pub fn new(
        host: i32,
        mosi_gpio: i32,
        miso_gpio: i32,
        sclk_gpio: i32,
        cs_gpio: i32,
        mode: i32,
        freq_hz: i32,
    ) -> Result<Self, WaiotError> {
        Self::new_with_max_transfer_size(
            host,
            mosi_gpio,
            miso_gpio,
            sclk_gpio,
            cs_gpio,
            mode,
            freq_hz,
            DEFAULT_MAX_TRANSFER_SIZE,
        )
    }

    pub fn new_with_max_transfer_size(
        host: i32,
        mosi_gpio: i32,
        miso_gpio: i32,
        sclk_gpio: i32,
        cs_gpio: i32,
        mode: i32,
        freq_hz: i32,
        max_transfer_size: i32,
    ) -> Result<Self, WaiotError> {
        if unsafe { spi_bus_init(host, mosi_gpio, miso_gpio, sclk_gpio, max_transfer_size) } != 0 {
            return Err(WaiotError);
        }

        let handle = unsafe { spi_device_add(host, cs_gpio, mode, freq_hz) };
        if handle < 0 {
            return Err(WaiotError);
        }

        Ok(Self { handle })
    }

    fn transfer_raw(
        &mut self,
        tx_ptr: *const u8,
        rx_ptr: *mut u8,
        len: usize,
    ) -> Result<(), WaiotError> {
        let ret = unsafe { spi_transfer(self.handle, tx_ptr as i32, rx_ptr as i32, len) };
        (ret == 0).then_some(()).ok_or(WaiotError)
    }

    fn delay_raw(&mut self, ns: u32) -> Result<(), WaiotError> {
        let ret = unsafe { delay_ns(ns) };
        (ret == 0).then_some(()).ok_or(WaiotError)
    }
}

impl ErrorType for SpiDevice {
    type Error = WaiotError;
}

impl SpiDeviceTrait for SpiDevice {
    fn transaction(&mut self, operations: &mut [Operation<'_, u8>]) -> Result<(), Self::Error> {
        if unsafe { spi_acquire(self.handle) } != 0 {
            return Err(WaiotError);
        }

        let mut result = Ok(());
        for op in operations {
            result = match op {
                Operation::Read(buf) => {
                    self.transfer_raw(core::ptr::null(), buf.as_mut_ptr(), buf.len())
                }
                Operation::Write(buf) => {
                    self.transfer_raw(buf.as_ptr(), core::ptr::null_mut(), buf.len())
                }
                Operation::Transfer(read, write) => {
                    if read.len() != write.len() {
                        Err(WaiotError)
                    } else {
                        self.transfer_raw(write.as_ptr(), read.as_mut_ptr(), write.len())
                    }
                }
                Operation::TransferInPlace(buf) => {
                    self.transfer_raw(buf.as_ptr(), buf.as_mut_ptr(), buf.len())
                }
                Operation::DelayNs(ns) => self.delay_raw(*ns),
            };

            if result.is_err() {
                break;
            }
        }

        let release_result = unsafe { spi_release(self.handle) };
        if result.is_err() {
            result
        } else if release_result == 0 {
            Ok(())
        } else {
            Err(WaiotError)
        }
    }
}
