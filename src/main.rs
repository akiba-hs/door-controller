#![no_std]
#![no_main]

mod engine;
mod serial;

use arduino_hal::delay_ms;
use arduino_hal::prelude::*;
use lock::{InputSignal, Lock, OutputAction, OutputProcessor, State, StateInspector};
use crate::engine::{AbstractEngine, Engine, EngineSpeed, RotateParams};
use crate::serial::Serial;
use core::fmt::Write;

use panic_halt as _;

struct EngineOutput<E: AbstractEngine> {
    lock_rotation: RotateParams,
    unlock_rotation: RotateParams,
    engine: E,
}

impl<E: AbstractEngine> EngineOutput<E> {
    pub fn init(lock_rotation: RotateParams, unlock_rotation: RotateParams, engine: E) -> Self {
        Self {
            lock_rotation,
            unlock_rotation,
            engine,
        }
    }
}

impl<E: AbstractEngine> OutputProcessor for EngineOutput<E> {
    fn process(&mut self, action: OutputAction) {
        match action {
            OutputAction::Lock => {
                self.engine.rotate(&self.lock_rotation);
            }
            OutputAction::Unlock => {
                self.engine.rotate(&self.unlock_rotation);
            }
            OutputAction::Nop => {}
        }
    }
}

#[derive(Clone)]
struct Logger<W: Write>(W);

impl<W: Write> Logger<W> {
    pub fn new(writer: W) -> Self {
        Self(writer)
    }
}

impl<const T: u32, W: Write> StateInspector<T> for Logger<W> {
    fn process(&mut self, input: InputSignal, old_state: State<T>, new_state: State<T>, output: OutputAction) {
        if old_state != new_state {
            writeln!(self.0, "Input({:?}) ====> {:?} -> {:?} ====> Output({:?})\r", input, old_state, new_state, output).unwrap();
        }
    }
}

#[arduino_hal::entry]
fn main() -> ! {
    let mut serial = Serial::new();
    writeln!(serial, "Initialization process begins...\r").unwrap();
    writeln!(serial, "\r
============================\r
      ___  _    _ _\r
 / _ \\| |  (_) |\r
/ /_\\ \\ | ___| |__   __ _\r
|  _  | |/ / | '_ \\ / _` |\r
| | | |   <| | |_) | (_| |\r
\\_| |_/_|\\_\\_|_.__/ \\__,_|\r
============================\r
\r").unwrap();

    writeln!(serial, "Initializing pins...\r").unwrap();
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let dir = pins.d2.into_output();
    let step = pins.d3.into_output();
    let user = pins.d4.into_floating_input();
    let unlock = pins.d5.into_floating_input();
    let detect = pins.d9.into_pull_up_input();
    let enable = pins.d7.into_output();
    // let buzzer = pins.d8.into_output();
    // let ext1 = pins.d9.into_output();
    // let ext2 = pins.d10.into_output();

    // wait for K5
    while !user.is_high() { }

    writeln!(serial, "Initializing engine...\r").unwrap();
    let mut engine = Engine::new(dir, step, enable);
    engine.init_pins();
    engine.rotate(&RotateParams::new().turns(8).counterclockwise().speed(EngineSpeed::Medium));
    engine.rotate(&RotateParams::new().turns(5).clockwise().speed(EngineSpeed::Medium));
    let lock_rot = RotateParams::new().turns(2).counterclockwise().speed(EngineSpeed::Medium);
    let unlock_rot = lock_rot.clone().clockwise();
    let output = EngineOutput::init(lock_rot, unlock_rot, engine);

    writeln!(serial, "Initializing lock...\r").unwrap();
    let logger = Logger::new(serial.clone());
    let mut lock: Lock<_, _, 30> = Lock::new(output, logger);

    writeln!(serial, "Initialization done, main loop begins here...\r").unwrap();
    writeln!(serial, "-----------------------------------------------------\r").unwrap();
    
    let mut s = arduino_hal::default_serial!(dp, pins, 9600);

    loop {
        if detect.is_low() {
            lock.door_closed();
        } else {
            lock.door_opened();
        }
        if unlock.is_high() {
            lock.unlock();
        }
        if let Ok(b1) = s.read() {
            if let Ok(b2) = s.read() {
                if let Ok(b3) = s.read() {
                    if let Ok(b4) = s.read() {
                        if char::from(b1) == 'u' &&
                           char::from(b2) == 'n' &&
                           char::from(b3) == 'l' &&
                           char::from(b2) == 'k'  {
                            lock.unlock();
                        }
                    }
                }
            }
        }
        lock.tick();
        delay_ms(50);
    }
}