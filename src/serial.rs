use core::fmt::Write;

use arduino_hal::prelude::*;
use arduino_hal::clock::MHz16;
use arduino_hal::hal::Usart;
use arduino_hal::hal::port::{PD0, PD1};
use arduino_hal::pac::USART0;
use arduino_hal::port::Pin;
use arduino_hal::port::mode::{Input, Output};

pub struct Serial(Usart<USART0, Pin<Input, PD0>, Pin<Output, PD1>, MHz16>);

impl Serial {
    pub fn new(serial: Usart<USART0, Pin<Input, PD0>, Pin<Output, PD1>, MHz16>) -> Self {
        Self(serial)
    }

    pub fn read(&mut self) -> Option<u8> {
        self.0.read().ok()
    }
}

impl Write for Serial {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for b in s.bytes() {
            self.0.write_byte(b);
        }
        Ok(())
    }
}