#![no_std]
#![no_main]

mod engine;
mod serial;

use core::marker::PhantomData;
use lock::{InputSignal, Lock, OutputAction, OutputProcessor, State, StateInspector};
use ruduino::Pin;
use ruduino::cores::current::port::{D2, D3, D4, D5};
use ruduino::delay::delay_ms;
use crate::engine::{AbstractEngine, Engine, RotateParams};
use crate::serial::Serial;
use core::fmt::Write;

type PinUnlock = D2;
type PinDir = D3;
type PinStep = D4;
type PinDetect = D5;
type PinEnable = D6;

type LockEngine = Engine<PinDir, PinStep, PinEnable>;

struct EngineOutput<E: AbstractEngine> {
    lock_rotation: RotateParams,
    unlock_rotation: RotateParams,
    _phantom: PhantomData<E>,
}

impl<E: AbstractEngine> EngineOutput<E> {
    pub fn init(init_rotation: RotateParams, lock_rotation: RotateParams, unlock_rotation: RotateParams) -> Self {
        E::init();
        E::rotate(&init_rotation);
        Self {
            lock_rotation,
            unlock_rotation,
            _phantom: PhantomData
        }
    }
}

impl<E: AbstractEngine> OutputProcessor for EngineOutput<E> {
    fn process(&mut self, action: OutputAction) {
        match action {
            OutputAction::Lock => {
                E::rotate(&self.lock_rotation);
            }
            OutputAction::Unlock => {
                E::rotate(&self.unlock_rotation);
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
        writeln!(self.0, "Input({:?}) ====> {:?} -> {:?} ====> Output({:?})", input, old_state, new_state, output).unwrap();
    }
}

fn run_loop<const T: u32, OP: OutputProcessor, SI: StateInspector<T>>(lock: &mut Lock<OP, SI, T>) -> ! {
    loop {
        if PinDetect::is_high() {
            lock.door_closed();
        } else {
            lock.door_opened();
        }
        if PinUnlock::is_high() {
            lock.unlock();
        }
        if let Some(b) = ruduino::legacy::serial::try_receive() {
            if char::from(b) == 'u' {
                lock.unlock();
            }
        }
        lock.tick();
        delay_ms(50);
    }
}

#[no_mangle]
pub extern fn main() {
    let mut serial = Serial::new();
    writeln!(serial, "Initialization process begins...").unwrap();
    writeln!(serial, r"
============================
      ___  _    _ _
 / _ \| |  (_) |
/ /_\ \ | ___| |__   __ _
|  _  | |/ / | '_ \ / _` |
| | | |   <| | |_) | (_| |
\_| |_/_|\_\_|_.__/ \__,_|
============================
").unwrap();

    writeln!(serial, "Initializing pins...").unwrap();
    PinDetect::set_input();
    PinUnlock::set_input();

    writeln!(serial, "Initializing engine...").unwrap();
    let init_rot = RotateParams::new().turns(10).counterclockwise();
    let lock_rot = RotateParams::new().turns(10).counterclockwise();
    let unlock_rot = lock_rot.clone().clockwise();
    let output: EngineOutput<LockEngine> = EngineOutput::init(init_rot, lock_rot, unlock_rot);

    writeln!(serial, "Initializing lock...").unwrap();
    let logger = Logger::new(Serial::new());
    let mut lock: Lock<_, _, 100> = Lock::new(output, logger);

    writeln!(serial, "Initialization done, main loop begins here...").unwrap();
    writeln!(serial, "-----------------------------------------------------").unwrap();
    run_loop(&mut lock);
}