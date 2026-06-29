use crate::WaiotError;
use embedded_hal::i2c::{ErrorType, I2c, Operation, SevenBitAddress};

const DEFAULT_TICKS_TO_WAIT: i32 = 1000;

#[link(wasm_import_module = "wasi:i2c")]
unsafe extern "C" {
    fn i2c_param_config(port: i32, sda_gpio: i32, scl_gpio: i32, freq_hz: i32) -> i32;
    fn i2c_driver_install(port: i32) -> i32;
    fn i2c_master_write(
        port: i32,
        addr: i32,
        write_buff_ptr: i32,
        write_size: i32,
        ticks_to_wait: i32,
    ) -> i32;
    fn i2c_master_read(
        port: i32,
        addr: i32,
        read_buff_ptr: i32,
        read_size: i32,
        ticks_to_wait: i32,
    ) -> i32;
    fn i2c_master_write_read(
        port: i32,
        addr: i32,
        write_buff_ptr: i32,
        write_size: i32,
        read_buff_ptr: i32,
        read_size: i32,
        ticks_to_wait: i32,
    ) -> i32;
}

pub struct I2cBus {
    port: i32,
    ticks_to_wait: i32,
}

impl I2cBus {
    pub fn new(port: i32, sda_gpio: i32, scl_gpio: i32, freq_hz: i32) -> Result<Self, WaiotError> {
        Self::new_with_timeout(port, sda_gpio, scl_gpio, freq_hz, DEFAULT_TICKS_TO_WAIT)
    }

    pub fn new_with_timeout(
        port: i32,
        sda_gpio: i32,
        scl_gpio: i32,
        freq_hz: i32,
        ticks_to_wait: i32,
    ) -> Result<Self, WaiotError> {
        if unsafe { i2c_param_config(port, sda_gpio, scl_gpio, freq_hz) } != 0 {
            return Err(WaiotError);
        }
        if unsafe { i2c_driver_install(port) } != 0 {
            return Err(WaiotError);
        }

        Ok(Self {
            port,
            ticks_to_wait,
        })
    }

    fn write_raw(&mut self, addr: SevenBitAddress, buf: &[u8]) -> Result<(), WaiotError> {
        let ret = unsafe {
            i2c_master_write(
                self.port,
                i32::from(addr),
                buf.as_ptr() as i32,
                buf.len() as i32,
                self.ticks_to_wait,
            )
        };
        (ret == 0).then_some(()).ok_or(WaiotError)
    }

    fn read_raw(&mut self, addr: SevenBitAddress, buf: &mut [u8]) -> Result<(), WaiotError> {
        let ret = unsafe {
            i2c_master_read(
                self.port,
                i32::from(addr),
                buf.as_mut_ptr() as i32,
                buf.len() as i32,
                self.ticks_to_wait,
            )
        };
        (ret == 0).then_some(()).ok_or(WaiotError)
    }

    fn write_read_raw(
        &mut self,
        addr: SevenBitAddress,
        write: &[u8],
        read: &mut [u8],
    ) -> Result<(), WaiotError> {
        let ret = unsafe {
            i2c_master_write_read(
                self.port,
                i32::from(addr),
                write.as_ptr() as i32,
                write.len() as i32,
                read.as_mut_ptr() as i32,
                read.len() as i32,
                self.ticks_to_wait,
            )
        };
        (ret == 0).then_some(()).ok_or(WaiotError)
    }
}

impl ErrorType for I2cBus {
    type Error = WaiotError;
}

impl I2c for I2cBus {
    fn transaction(
        &mut self,
        address: SevenBitAddress,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Self::Error> {
        match operations {
            [] => Ok(()),
            [Operation::Write(write)] => self.write_raw(address, write),
            [Operation::Read(read)] => self.read_raw(address, read),
            [Operation::Write(write), Operation::Read(read)] => {
                self.write_read_raw(address, write, read)
            }
            _ => Err(WaiotError),
        }
    }
}
