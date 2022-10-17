#![feature(abi_avr_interrupt)]
#![no_std]
#![no_main]

mod engine;
mod interrupt;

use core::time::Duration;
use ruduino::{Pin, Register, RegisterBits};
use ruduino::cores::current::port::{D2, D3, D4, D5};
use ruduino::cores::current::{PCICR, PCMSK2};
use ruduino::delay::delay_ms;
use ringbuffer::{ConstGenericRingBuffer, RingBufferRead, RingBufferWrite};
use ruduino::legacy::serial;
use crate::engine::{Engine, EngineSpeed, RotateDirection, RotateParams};

type PinUnlock = D2;
type PinDir = D3;
type PinStep = D4;
type PinDetect = D5;

type DoorEngine = Engine<PinDir, PinStep>;

fn rotate_lock() -> RotateParams {
    RotateParams::new().clockwise().turns(5).speed(EngineSpeed::Medium)
}

fn rotate_unlock() -> RotateParams {
    RotateParams::new().counterclockwise().turns(5).speed(EngineSpeed::Medium)
}

pub enum Action {
    Lock,
    Unlock,
    ResetTimer,
}

static mut RING: Option<ConstGenericRingBuffer<Action, 8>> = None;

fn perform_action(action: Action) {
    if let Some(ring) = unsafe { &mut RING } {
        ring.push(action);
    }
}

pub fn serial_print(s: &str) {
    for b in s.bytes() {
        serial::transmit(b);
    }
}

pub fn serial_println(s: &str) {
    serial_print(s);
    serial::transmit(b'\r');
    serial::transmit(b'\n');
}

fn run_loop() -> ! {
    *unsafe { &mut RING } = Some(ConstGenericRingBuffer::new());
    perform_action(Action::Lock);
    let mut is_locked = true;
    let mut time_to_lock: Option<u32> = None;
    loop {
        let is_closed = PinDetect::is_high();
        if !is_closed && time_to_lock.is_some() {
            serial_println("timer cleared");
            time_to_lock = None;
        }
        if is_closed && time_to_lock == None {
            serial_println("timer started");
            time_to_lock = Some(3000);
        }
        if PinUnlock::is_high() {
            serial_println("unlock btn pressed");
            perform_action(Action::Unlock);
        }
        if let Some(action) = unsafe { RING.as_mut() }.unwrap().dequeue() {
            match action {
                Action::Lock => {
                    serial_println("-> lock");
                    if !is_locked {
                        serial_println("locking");
                        DoorEngine::rotate(&rotate_lock());
                        is_locked = true;
                        time_to_lock = Some(3000);
                        serial_println("locked");
                    }
                },
                Action::Unlock => {
                    serial_println("-> unlock");
                    if is_locked {
                        serial_println("unlocking");
                        DoorEngine::rotate(&rotate_unlock());
                        is_locked = false;
                        time_to_lock = None;
                        serial_println("unlocked");
                    }
                },
                Action::ResetTimer => {
                    serial_println("-> reset timer");
                    if is_closed {
                        serial_println("resetting timer");
                        time_to_lock = Some(3000);
                    }
                }
            }
        }
        // read serial
        if let Some(b) = serial::try_receive() {
            if char::from(b) == 'u' {
                serial_println("received 'u'");
                perform_action(Action::Unlock);
            }
        }
        if let Some(t) = time_to_lock.as_mut() {
            *t -= 50;
            if *t == 0 {
                serial_println("timer is up!");
                perform_action(Action::Lock);
                time_to_lock = None;
            }
        }
        delay_ms(50);
    }
}

isr!(PinChangeInterruptRequest2, {
    perform_action(Action::ResetTimer);
});

#[no_mangle]
pub extern fn main() {
    DoorEngine::init();
    PinDetect::set_input();

    //PCICR::set(RegisterBits::new(0b100));
    //PCMSK2::set(RegisterBits::new(0b100));


    const BAUD: u32 = 9600;
    const UBRR: u16 = (ruduino::config::CPU_FREQUENCY_HZ / 16 / BAUD - 1) as u16;

    serial::Serial::new(UBRR)
        .character_size(serial::CharacterSize::EightBits)
        .mode(serial::Mode::Asynchronous)
        .parity(serial::Parity::Disabled)
        .stop_bits(serial::StopBits::OneBit)
        .configure();


    run_loop();
}
