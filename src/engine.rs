use core::marker::PhantomData;
use ruduino::delay::delay_us;
use ruduino::Pin;
use core::time::Duration;

#[derive(Clone)]
pub enum RotateDirection {
    Clockwise,
    CounterClockwise,
}

pub trait AbstractEngine {
    fn init();
    fn rotate(params: &RotateParams);
}

pub struct Engine<PinDir: Pin, PinStep: Pin, PinEnable: Pin> {
    _phantom_dir: PhantomData<PinDir>,
    _phantom_step: PhantomData<PinStep>,
    _phantom_enable: PhantomData<PinEnable>,
}

impl<PinDir: Pin, PinStep: Pin, PinEnable: Pin> AbstractEngine for Engine<PinDir, PinStep, PinEnable> {
    fn init() {
        PinDir::set_output();
        PinStep::set_output();
        PinEnable::set_output();
        PinEnable::set_high();
        PinStep::set_low();
        PinDir::set_low();
    }

    /// direction - по часовой или против часовой,
    /// steps - на сколько повернуть,
    /// impulse_delay - задержка между шагами (мин 2 мс)
    fn rotate(params: &RotateParams) {
        match params.direction {
            RotateDirection::Clockwise => PinDir::set_low(),
            RotateDirection::CounterClockwise => PinDir::set_high(),
        }

        let half_impulse_delay = params.impulse_delay.as_micros() as u64 / 2;

        PinEnable::set_low();

        for _ in 0..params.steps {
            PinStep::set_high();
            delay_us(half_impulse_delay);
            PinStep::set_low();
            delay_us(half_impulse_delay);
        }

        PinEnable::set_high();
    }
}

pub enum EngineSpeed {
    Max,
    Medium,
    Slow,
}

impl EngineSpeed {
    pub fn as_impulse_delay(&self) -> Duration {
        match self {
            EngineSpeed::Max => Duration::from_millis(2),
            EngineSpeed::Medium => Duration::from_millis(10),
            EngineSpeed::Slow => Duration::from_millis(30),
        }
    }
}

#[derive(Clone)]
pub struct RotateParams {
    direction: RotateDirection,
    steps: u32,
    impulse_delay: Duration,
}

impl RotateParams {
    const ONE_TURN: u32 = 200;

    pub fn new() -> Self {
        Self {
            direction: RotateDirection::Clockwise,
            steps: Self::ONE_TURN,
            impulse_delay: EngineSpeed::Max.as_impulse_delay(),
        }
    }

    pub fn clockwise(mut self) -> Self {
        self.direction = RotateDirection::Clockwise;
        self
    }

    pub fn counterclockwise(mut self) -> Self {
        self.direction = RotateDirection::CounterClockwise;
        self
    }

    pub fn turns(mut self, turns: u32) -> Self {
        self.steps = turns * Self::ONE_TURN;
        self
    }

    pub fn steps(mut self, steps: u32) -> Self {
        self.steps = steps;
        self
    }

    pub fn degrees(mut self, degrees: u32) -> Self {
        self.steps = degrees * Self::ONE_TURN / 360;
        self
    }

    pub fn speed(mut self, speed: EngineSpeed) -> Self {
        self.impulse_delay = speed.as_impulse_delay();
        self
    }

    pub fn impulse_delay(mut self, impulse_delay: Duration) -> Self {
        self.impulse_delay = impulse_delay;
        self
    }
}
