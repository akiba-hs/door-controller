#![cfg_attr(not(test), no_std)]

#[derive(Clone, Copy, Debug)]
pub enum InputSignal {
    Close,
    Open,
    Unlock,
    Tick,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OutputAction {
    Lock,
    Unlock,
    Nop,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State<const TICKS_TO_LOCK: u32> {
    UnlockedOpened,
    UnlockedClosed { time_to_lock: u32 },
    Locked,
}

impl<const TICKS_TO_LOCK: u32> State<TICKS_TO_LOCK> {
    pub fn next_state(self, input: InputSignal) -> (State<TICKS_TO_LOCK>, OutputAction) {
        match &self {
            State::UnlockedOpened => {
                if let InputSignal::Close = input {
                    return (State::UnlockedClosed { time_to_lock: TICKS_TO_LOCK }, OutputAction::Nop)
                }
                (self, OutputAction::Nop)
            }
            State::UnlockedClosed { time_to_lock } => {
                if let InputSignal::Open = input {
                    return (State::UnlockedOpened, OutputAction::Nop)
                }
                if let InputSignal::Tick = input {
                    return if *time_to_lock > 0 {
                        (State::UnlockedClosed { time_to_lock: time_to_lock - 1 }, OutputAction::Nop)
                    } else {
                        (State::Locked, OutputAction::Lock)
                    }
                }
                (self, OutputAction::Nop)
            }
            State::Locked => {
                if let InputSignal::Unlock = input {
                    return (State::UnlockedClosed { time_to_lock: TICKS_TO_LOCK }, OutputAction::Unlock)
                }
                (self, OutputAction::Nop)
            }
        }
    }
}

pub trait OutputProcessor {
    fn process(&mut self, action: OutputAction);
}

pub trait StateInspector<const T: u32> {
    fn process(&mut self, input: InputSignal, old_state: State<T>, new_state: State<T>, output: OutputAction);
}

pub struct DefaultStateInspector;

impl<const T: u32> StateInspector<T> for DefaultStateInspector {
    fn process(&mut self, _input: InputSignal, _old_state: State<T>, _new_state: State<T>, _output: OutputAction) {
    }
}

pub struct Lock<OP: OutputProcessor, SI: StateInspector<TICKS_TO_LOCK>, const TICKS_TO_LOCK: u32> {
    current_state: State<TICKS_TO_LOCK>,
    check_state_1: State<TICKS_TO_LOCK>,
    check_state_2: State<TICKS_TO_LOCK>,
    output_processor: OP,
    state_inspector: SI,
}

impl<OP: OutputProcessor, SI: StateInspector<TICKS_TO_LOCK>, const TICKS_TO_LOCK: u32> Lock<OP, SI, TICKS_TO_LOCK> {
    pub fn new(output_processor: OP, state_inspector: SI) -> Lock<OP, SI, TICKS_TO_LOCK> {
        Self {
            current_state: State::Locked,
            check_state_1: State::Locked,
            check_state_2: State::Locked,
            output_processor,
            state_inspector,
        }
    }

    pub fn current_state(&self) -> &State<TICKS_TO_LOCK> {
        &self.current_state
    }

    pub fn inspector(&self) -> &SI {
        &self.state_inspector
    }

    pub fn processor(&self) -> &OP {
        &self.output_processor
    }

    fn process_input(&mut self, input: InputSignal) {
        let (mut new_state, mut output_action) = self.current_state.next_state(input);
        let (new_check_state_1, output_check_action_1) = self.check_state_1.next_state(input);
        let (new_check_state_2, output_check_action_2) = self.check_state_2.next_state(input);
        if new_state != new_check_state_1 || new_state != new_check_state_2 {
            if new_check_state_1 == new_check_state_2 {
                new_state = new_check_state_1;
                output_action = output_check_action_1;
            }
        }
        if output_action != output_check_action_1 || output_action != output_check_action_2 {
            if output_check_action_1 == output_check_action_2 {
                new_state = new_check_state_1;
                output_action = output_check_action_1;
            }
        }
        self.state_inspector.process(input, self.current_state, new_state, output_action);
        self.current_state = new_state;
        self.check_state_1 = new_state;
        self.check_state_2 = new_state;
        self.output_processor.process(output_action);
    }

    pub fn tick(&mut self) {
        self.process_input(InputSignal::Tick)
    }

    pub fn door_opened(&mut self) {
        self.process_input(InputSignal::Open)
    }

    pub fn door_closed(&mut self) {
        self.process_input(InputSignal::Close)
    }

    pub fn unlock(&mut self) {
        self.process_input(InputSignal::Unlock)
    }
}

#[cfg(test)]
mod tests {
    use std::vec::Vec;
    use super::*;

    struct Inspector;

    impl<const T: u32> StateInspector<T> for Inspector {
        fn process(&mut self, input: InputSignal, old_state: State<T>, new_state: State<T>, output: OutputAction) {
            if old_state != new_state {
                println!("Input({:?}) ====> {:?} -> {:?} ====> Output({:?})", input, old_state, new_state, output);
            }
        }
    }

    struct OutputCollector(Vec<OutputAction>);

    impl OutputCollector {
        pub fn new() -> Self {
            Self(Vec::new())
        }

        pub fn vec(&self) -> &Vec<OutputAction> {
            &self.0
        }
    }

    impl OutputProcessor for OutputCollector {
        fn process(&mut self, action: OutputAction) {
            match action {
                OutputAction::Nop => {},
                _ => self.0.push(action)
            }
        }
    }

    fn ticks<OP: OutputProcessor, SI: StateInspector<T>, const T: u32>(lock: &mut Lock<OP, SI, T>, n: usize) {
        for _ in 0..n {
            lock.tick();
        }
    }

    #[test]
    fn test_lock() {
        let mut lock: Lock<_, _, 3> = Lock::new(OutputCollector::new(), Inspector);
        lock.unlock();
        lock.door_closed();
        ticks(&mut lock, 2);
        lock.door_opened();
        ticks(&mut lock, 5);
        lock.door_closed();
        ticks(&mut lock, 5);
        let outputs = lock.output_processor.vec();
        println!("{:?}", outputs);
        assert_eq!(outputs[0], OutputAction::Unlock);
        assert_eq!(outputs[1], OutputAction::Lock);
    }
}