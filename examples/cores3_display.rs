#![no_std]
#![no_main]

use embedded_graphics::{
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{PrimitiveStyleBuilder, Rectangle},
};
use embedded_hal::delay::DelayNs;
use embedded_hal::i2c::I2c;
use embedded_hal_waiot::{WaiotError, delay::Delay, gpio::Pin, i2c::I2cBus, spi::SpiDevice};
use mipidsi::{
    Builder,
    interface::SpiInterface,
    models::ILI9342CRgb565,
    options::{ColorInversion, ColorOrder},
};

const I2C_PORT: i32 = 0;
const PIN_I2C_SDA: i32 = 12;
const PIN_I2C_SCL: i32 = 11;
const I2C_FREQUENCY_HZ: i32 = 400_000;

const AXP2101_ADDR: u8 = 0x34;
const AXP2101_REG_LDO_ENABLE: u8 = 0x90;
const AXP2101_REG_DLDO1_VOLTAGE: u8 = 0x99;
const AXP2101_DLDO1_ENABLE: u8 = 0x80;
const AXP2101_DLDO1_3300MV: u8 = 0x1c;

const AW9523B_ADDR: u8 = 0x58;
const AW9523B_REG_OUTPUT_P1: u8 = 0x03;
const AW9523B_REG_CONFIG_P1: u8 = 0x05;
const AW9523B_REG_LEDMODE_P1: u8 = 0x13;
const AW9523B_P1_CAM_RST: u8 = 0x01;
const AW9523B_P1_LCD_RST: u8 = 0x02;
const AW9523B_CONFIG_P1_LCD_CAM_OUTPUT: u8 = 0xfc;

const SPI_HOST: i32 = 1;
const PIN_MOSI: i32 = 37;
const PIN_MISO: i32 = -1;
const PIN_SCLK: i32 = 36;
const PIN_CS: i32 = 3;
const PIN_DC: i32 = 35;

const SPI_MODE: i32 = 0;
const SPI_FREQUENCY_HZ: i32 = 40_000_000;
const MAX_TRANSFER_SIZE: i32 = 4096;

#[unsafe(no_mangle)]
pub extern "C" fn main() -> i32 {
    let mut delay = Delay;
    let mut display_buffer = [0_u8; 512];

    if init_cores3_display_power(&mut delay).is_err() {
        return -4;
    }

    let spi = match SpiDevice::new_with_max_transfer_size(
        SPI_HOST,
        PIN_MOSI,
        PIN_MISO,
        PIN_SCLK,
        PIN_CS,
        SPI_MODE,
        SPI_FREQUENCY_HZ,
        MAX_TRANSFER_SIZE,
    ) {
        Ok(spi) => spi,
        Err(_) => return -1,
    };
    let dc = match Pin::new_output(PIN_DC) {
        Ok(pin) => pin,
        Err(_) => return -5,
    };
    let interface = SpiInterface::new(spi, dc, &mut display_buffer);

    let mut display = match Builder::new(ILI9342CRgb565, interface)
        .invert_colors(ColorInversion::Inverted)
        .color_order(ColorOrder::Bgr)
        .init(&mut delay)
    {
        Ok(display) => display,
        Err(_) => return -2,
    };

    let style = PrimitiveStyleBuilder::new()
        .fill_color(Rgb565::GREEN)
        .build();

    if Rectangle::new(Point::zero(), Size::new(320, 240))
        .into_styled(style)
        .draw(&mut display)
        .is_err()
    {
        return -3;
    }

    loop {
        delay.delay_ms(1000);
    }
}

fn init_cores3_display_power(delay: &mut Delay) -> Result<(), WaiotError> {
    let mut i2c = I2cBus::new(I2C_PORT, PIN_I2C_SDA, PIN_I2C_SCL, I2C_FREQUENCY_HZ)?;

    init_aw9523b_display_reset(&mut i2c, delay)?;
    enable_axp2101_backlight(&mut i2c)?;

    Ok(())
}

fn init_aw9523b_display_reset(i2c: &mut I2cBus, delay: &mut Delay) -> Result<(), WaiotError> {
    i2c.write(AW9523B_ADDR, &[AW9523B_REG_LEDMODE_P1, 0xff])?;
    i2c.write(
        AW9523B_ADDR,
        &[
            AW9523B_REG_OUTPUT_P1,
            AW9523B_P1_CAM_RST | AW9523B_P1_LCD_RST,
        ],
    )?;
    i2c.write(
        AW9523B_ADDR,
        &[AW9523B_REG_CONFIG_P1, AW9523B_CONFIG_P1_LCD_CAM_OUTPUT],
    )?;

    i2c.write(AW9523B_ADDR, &[AW9523B_REG_OUTPUT_P1, AW9523B_P1_CAM_RST])?;
    delay.delay_us(10);
    i2c.write(
        AW9523B_ADDR,
        &[
            AW9523B_REG_OUTPUT_P1,
            AW9523B_P1_CAM_RST | AW9523B_P1_LCD_RST,
        ],
    )?;
    delay.delay_ms(120);

    Ok(())
}

fn enable_axp2101_backlight(i2c: &mut I2cBus) -> Result<(), WaiotError> {
    i2c.write(
        AXP2101_ADDR,
        &[AXP2101_REG_DLDO1_VOLTAGE, AXP2101_DLDO1_3300MV],
    )?;

    let mut ldo_enable = [0_u8];
    i2c.write_read(AXP2101_ADDR, &[AXP2101_REG_LDO_ENABLE], &mut ldo_enable)?;
    i2c.write(
        AXP2101_ADDR,
        &[AXP2101_REG_LDO_ENABLE, ldo_enable[0] | AXP2101_DLDO1_ENABLE],
    )?;

    Ok(())
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
