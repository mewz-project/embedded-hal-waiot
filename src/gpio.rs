use crate::WaiotError;
use embedded_hal::digital::{ErrorType, InputPin, OutputPin};

#[link(wasm_import_module = "wasi:digital")]
unsafe extern "C" {
    fn gpio_set_pin_mode(pin: i32, dir: i32) -> i32;
    fn gpio_read(pin: i32) -> i32;
    fn gpio_write(pin: i32, value: i32) -> i32;
}

pub struct Input;
pub struct Output;

pub struct Pin<DIR> {
    pin: i32,
    _dir: core::marker::PhantomData<DIR>,
}

impl Pin<Input> {
    pub fn new_input(pin: i32) -> Result<Self, WaiotError> {
        if unsafe { gpio_set_pin_mode(pin, 0) } != 0 {
            return Err(WaiotError);
        }
        Ok(Self {
            pin,
            _dir: core::marker::PhantomData,
        })
    }
}

impl Pin<Output> {
    pub fn new_output(pin: i32) -> Result<Self, WaiotError> {
        if unsafe { gpio_set_pin_mode(pin, 1) } != 0 {
            return Err(WaiotError);
        }
        Ok(Self {
            pin,
            _dir: core::marker::PhantomData,
        })
    }
}

impl<DIR> ErrorType for Pin<DIR> {
    type Error = WaiotError;
}

impl InputPin for Pin<Input> {
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        match unsafe { gpio_read(self.pin) } {
            1 => Ok(true),
            0 => Ok(false),
            _ => Err(WaiotError),
        }
    }

    fn is_low(&mut self) -> Result<bool, Self::Error> {
        self.is_high().map(|v| !v)
    }
}

impl OutputPin for Pin<Output> {
    fn set_high(&mut self) -> Result<(), Self::Error> {
        match unsafe { gpio_write(self.pin, 1) } {
            0 => Ok(()),
            _ => Err(WaiotError),
        }
    }

    fn set_low(&mut self) -> Result<(), Self::Error> {
        match unsafe { gpio_write(self.pin, 0) } {
            0 => Ok(()),
            _ => Err(WaiotError),
        }
    }
}
