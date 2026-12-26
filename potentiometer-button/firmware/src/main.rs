#![no_std]
#![no_main]

use panic_halt as _;
use ufmt::uwriteln;
use arduino_hal::prelude::*;

const MAX_ZONE: u8 = match option_env!("MAX_ZONE") {
    Some(val) => match u8::from_str_radix(val, 10) {
        Ok(n) => n,
        Err(_) => panic!("MAX_ZONE must be a valid u8"),
    },
    None => 100,
};

#[arduino_hal::entry]
fn main() -> ! {
    // Take exclusive ownership of the Uno's hardware registers
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    // 115200 baud UART on D0/D1 (USB Serial)
    let mut serial = arduino_hal::default_serial!(dp, pins, 115200);
    let mut adc = arduino_hal::Adc::new(dp.ADC, Default::default());

    // Type-state pin configuration: each call consumes the raw pin
    let pot = pins.a0.into_analog_input(&mut adc);
    let btn = pins.d2.into_pull_up_input();
    let mut led = pins.d13.into_output();

    let mut active = true;
    let mut last_raw: u16 = 42069;
    let mut last_zone: u8 = 255;
    let mut btn_was_low = false;

    led.set_high();
    uwriteln!(&mut serial, "READY:{}", MAX_ZONE).unwrap();

    loop {
        if let Ok(b) = serial.read() {
            if b == b'P' {
                uwriteln!(&mut serial, "READY:{}", MAX_ZONE).unwrap();
                last_raw = 42069;
                last_zone = 255;
            }
        }
        // 1. Edge-detect button press (active-low because of internal pull-up)
        let btn_is_low = btn.is_low();
        if btn_is_low && !btn_was_low {
            active = !active;
            led.toggle();
            uwriteln!(&mut serial, "ACTIVE:{}", active as u8).unwrap();
            arduino_hal::delay_ms(30); // lazy debounce for a small demo
        }
        btn_was_low = btn_is_low;

        // 2. Read potentiometer only when active
        let raw = pot.analog_read(&mut adc); // 0..=1023

        // Hysteresis: ignore tiny +/- 8 ADC noise fluctuations
        if raw.abs_diff(last_raw) > 2 || last_raw == 42069 {
            last_raw = raw;
            let zone = (raw as u32 * (MAX_ZONE as u32 + 1) / 1024) as u8; // 5% jumps; 20 zones

            if zone != last_zone {
                last_zone = zone;
                uwriteln!(&mut serial, "ZONE:{} (raw:{})", zone, raw).unwrap();
            }
        }
        arduino_hal::delay_ms(10);
    }
}
