use core::fmt::Write;
use core::marker::PhantomData;
use ruduino::legacy::serial;

#[derive(Clone)]
pub struct Serial(PhantomData<()>);

impl Serial {
    pub fn new() -> Self {
        const BAUD: u32 = 9600;
        const UBRR: u16 = (ruduino::config::CPU_FREQUENCY_HZ / 16 / BAUD - 1) as u16;

        serial::Serial::new(UBRR)
            .character_size(serial::CharacterSize::EightBits)
            .mode(serial::Mode::Asynchronous)
            .parity(serial::Parity::Disabled)
            .stop_bits(serial::StopBits::OneBit)
            .configure();

        Self(PhantomData)
    }
}

impl Write for Serial {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for b in s.bytes() {
            serial::transmit(b);
        }
        Ok(())
    }
}