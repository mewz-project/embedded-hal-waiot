#![no_std]
#![no_main]

use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;
use embedded_hal_waiot::{delay::Delay, gpio::Pin};

// CoreS3 Grove Port B IO1 (physical GPIO8)
// Default pinmap is identity, so virtual pin number == physical pin number
const LED_PIN: i32 = 8;

#[unsafe(no_mangle)]
pub extern "C" fn main() -> i32 {
    let mut led = match Pin::new_output(LED_PIN) {
        Ok(pin) => pin,
        Err(_) => return -1,
    };
    let mut delay = Delay;

    loop {
        led.set_high().ok();
        delay.delay_ms(500);
        led.set_low().ok();
        delay.delay_ms(500);
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
