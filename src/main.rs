#![no_std]
#![no_main]

mod engine;

use core::time::Duration;
use ruduino::Pin;
use ruduino::cores::atmega328p::port::{D2, D3, D4};
use ruduino::delay::delay_ms;
use crate::engine::{Engine, EngineSpeed, RotateDirection, RotateParams};

type PinStep = D4;
type PinDir = D3;
type PinDetect = D2;

type DoorEngine = Engine<PinDir, PinStep>;

#[no_mangle]
pub extern fn main() {
    DoorEngine::init();
    PinDetect::set_input();

    loop {
        DoorEngine::rotate(&RotateParams::new().clockwise().degrees(360));
        DoorEngine::rotate(&RotateParams::new().counterclockwise().degrees(90).speed(EngineSpeed::Slow));
    }
}