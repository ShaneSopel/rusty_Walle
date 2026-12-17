use anyhow::{anyhow, Result};
use esp_idf_hal::{gpio::OutputPin, ledc::{config::TimerConfig, 
    LedcChannel, LedcDriver, LedcTimer, LedcTimerDriver, peripherals::peripherals,
    prelude::*}};

use super::DcMotor;


/// Truth Table For TB67H HBridge:
/// - `IN1 = PWM`, `IN2 = 0`   -> Forward (with coast decay during PWM off-time)
/// - `IN1 = 0`,   `IN2 = PWM` -> Reverse (with coast decay during PWM off-time)
/// - `IN1 = 0`,   `IN2 = 0`   -> Coast / Standby (outputs Hi-Z)
/// - `IN1 = MAX`, `IN2 = MAX` -> Short Brake (active dynamic braking)
pub struct Tb67h450Motor {
    in1: LedcDriver<'static>,
    in2: LedcDriver<'static>,
    max_duty: u32,
    inverted: bool,
    deadband: f32,
}

impl Tb67h450Motor {
    pub fn new<T, C1, C2, P1, P2>(
        timer: &'static LedcTimerDriver<'static, T>,
        ch1: impl Peripheral<P = C1> + 'static,
        pin1: impl Peripheral<P = P1> + 'static,
        ch2: impl Peripheral<P = C2> + 'static,
        pin2: impl Peripheral<P = P2> + 'static,
        inverted: bool,
    ) -> Result<Self>
    where
        T: LedcTimer + 'static,
        C1: LedcChannel<SpeedMode = T::SpeedMode>,
        C2: LedcChannel<SpeedMode = T::SpeedMode>,
        P1: OutputPin,
        P2: OutputPin,
    {
        let mut in1 = LedcDriver::new(ch1, timer, pin1)
            .map_err(|e| anyhow!("Failed to init TB67H450 IN1 LEDC: {:?}", e))?;
        let mut in2 = LedcDriver::new(ch2, timer, pin2)
            .map_err(|e| anyhow!("Failed to init TB67H450 IN2 LEDC: {:?}", e))?;

        let max_duty = in1.get_max_duty();
        in1.set_duty(0)?;
        in2.set_duty(0)?;

        Ok(Self {
            in1,
            in2,
            max_duty,
            inverted,
            deadband: 0.02,
        })
    }

    /// Creates and leaks a 20 kHz, 10-bit LEDC timer so both left and right
    /// tread motors can share a `'static` reference cleanly across threads.
    pub fn create_shared_timer<T: LedcTimer + 'static>(
        timer: impl Peripheral<P = T> + 'static,
    ) -> Result<&'static LedcTimerDriver<'static, T>> {
        let config = TimerConfig::new()
            .frequency(20.kHz().into())
            .resolution(Resolution::Bits10);

        let driver = LedcTimerDriver::new(timer, &config)
            .map_err(|e| anyhow!("Failed to create 20 kHz motor LEDC timer: {:?}", e))?;

        Ok(Box::leak(Box::new(driver)))
    }
}

impl DcMotor for Tb67h450Motor {
    type Error = anyhow::Error;

    fn set_throttle(&mut self, throttle: f32) -> Result<(), Self::Error> {
        let clamped = throttle.clamp(-1.0, 1.0);
        let signed = if self.inverted { -clamped } else { clamped };

        if signed.abs() < self.deadband {
            return self.coast();
        }

        let duty = (signed.abs() * self.max_duty as f32).round() as u32;
        let duty = duty.min(self.max_duty);

        if signed > 0.0 {
            self.in2.set_duty(0)?;
            self.in1.set_duty(duty)?;
        } else {
            self.in1.set_duty(0)?;
            self.in2.set_duty(duty)?;
        }

        Ok(())
    }

    fn coast(&mut self) -> Result<(), Self::Error> {
        self.in1.set_duty(0)?;
        self.in2.set_duty(0)?;
        Ok(())
    }

    fn brake(&mut self) -> Result<(), Self::Error> {
        self.in1.set_duty(self.max_duty)?;
        self.in2.set_duty(self.max_duty)?;
        Ok(())
    }
}