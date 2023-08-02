use core::fmt::Write;
use core::marker::PhantomData;

#[derive(Clone)]
pub struct Serial(PhantomData<()>);

impl Serial {
    pub fn new() -> Self {
        Self(PhantomData::default())
    }
}

impl Write for Serial {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let dp = arduino_hal::Peripherals::take().unwrap();
        let pins = arduino_hal::pins!(dp);
        let mut serial = arduino_hal::default_serial!(dp, pins, 9600);
        for b in s.bytes() {
            serial.write_byte(b);
        }
        Ok(())
    }
}