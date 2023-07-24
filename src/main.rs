#![no_std]
#![no_main]

mod engine;
mod serial;

use core::marker::PhantomData;
use lock::{InputSignal, Lock, OutputAction, OutputProcessor, State, StateInspector};
use ruduino::Pin;
use ruduino::cores::current::port::{D2, D3, D4, D5, D6, D7, D8, D9, D10};
use ruduino::delay::delay_ms;
use crate::engine::{AbstractEngine, Engine, EngineSpeed, RotateParams};
use crate::serial::Serial;
use core::fmt::Write;


type PinDir = D2;
type PinStep = D3;
type PinUnlock = D4;
type PinUserButton = D5;
type PinDetect = D6;
type PinEnable = D7;
type PinBuzzer = D8;
type PinExt1 = D9;
type PinExt2 = D10;

type LockEngine = Engine<PinDir, PinStep, PinEnable>;

struct EngineOutput<E: AbstractEngine> {
    lock_rotation: RotateParams,
    unlock_rotation: RotateParams,
    _phantom: PhantomData<E>,
}

impl<E: AbstractEngine> EngineOutput<E> {
    pub fn init(lock_rotation: RotateParams, unlock_rotation: RotateParams) -> Self {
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
        if old_state != new_state {
            writeln!(self.0, "Input({:?}) ====> {:?} -> {:?} ====> Output({:?})\r", input, old_state, new_state, output).unwrap();
        }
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
    PinDetect::set_input();
    PinUnlock::set_input();

    writeln!(serial, "Initializing engine...\r").unwrap();
    LockEngine::init();
    LockEngine::rotate(&RotateParams::new().turns(8).counterclockwise().speed(EngineSpeed::Medium));
    LockEngine::rotate(&RotateParams::new().turns(5).clockwise().speed(EngineSpeed::Medium));
    let lock_rot = RotateParams::new().turns(2).counterclockwise().speed(EngineSpeed::Medium);
    let unlock_rot = lock_rot.clone().clockwise();
    let output: EngineOutput<LockEngine> = EngineOutput::init(lock_rot, unlock_rot);

    writeln!(serial, "Initializing lock...\r").unwrap();
    let logger = Logger::new(serial.clone());
    let mut lock: Lock<_, _, 30> = Lock::new(output, logger);

    writeln!(serial, "Initialization done, main loop begins here...\r").unwrap();
    writeln!(serial, "-----------------------------------------------------\r").unwrap();
    run_loop(&mut lock);
}