use std::cell::RefCell;
use std::sync::{Arc,Mutex};
use esp_idf_sys::EspError;
use pwm_pca9685::Channel;
use critical_section::Mutex as CsMutex;

use crate::actuators::{
    ServoActuator,
    pca9685_servo::{Pca9685Servo, PcaDriver},
};
use crate::diag::TelemetryState;

use super::WallEBody;
use crate::actuators::{
    ledc_servo::LedcServo,
    pololu_servo::{MaestroBus, MaestroChannel},
};
use crate::appendage_controller::body::Joint;
use crate::diag::TelemetryState;

#[derive(Clone, Copy)]
pub struct JointCal {
    pub channel: Channel,

    pub min_us: u16,
    pub max_us: u16,
    pub inverted: bool,
}

impl JointConfig {
    pub const fn new(channel: u8, min_us: u16, max_us: u16, inverted: bool) -> Self {
        Self {
            channel,
            min_us,
            max_us,
            inverted,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WallEMap {
    pub head_rotation: JointCal,
    pub neck_top: JointCal,
    pub neck_bot: JointCal,
    pub eye_left: JointCal,
    pub eye_right: JointCal,
    pub arm_left: JointCal,
    pub arm_right: JointCal,
}

impl Default for WallEMap {
    fn default() -> Self {
        // Safe initial MG90S pulse bounds (1000..=2000 us) — tune per mechanical linkage
        Self {
            head_rotation: JointCal {channel: Channel::C0, min_us: 600, max_us: 2400, inverted: false, home: 0.5},
            neck_top: JointCal {channel: Channel::C1, min_us: 600, max_us: 2400, inverted: false, home: 0.5},
            neck_bot: JointCal {channel: Channel::C2, min_us: 600, max_us: 2400, inverted: false, home: 0.5},
            eye_left: JointCal {channel: Channel::C3, min_us: 600, max_us: 2400, inverted: false, home: 0.5},
            eye_right: JointCal {channel: Channel::C4, min_us: 600, max_us: 2400, inverted: false, home: 0.5},
            arm_left: JointCal {channel: Channel::C5, min_us: 600, max_us: 2400, inverted: false, home: 0.5},
            arm_right: JointCal { channel: Channel::C6, min_us: 600, max_us: 2400, inverted: false, home: 0.5 },

        }
    }
}

impl WallEMap {
    pub fn build_body(
        &self,
        pca: &'static CsMutex<RefCell<PcaDriver>>,
        telemetry: Arc<Mutex<TelemetryState>>,
    ) -> WallEBody {
        let make_ch = |cal: JointCal| -> Box<dyn ServoActuator<Error = EspError>> {
            Box::new(Pca9685Servo::new(
                pca,
                cal.channel,
                cal.min_us,
                cal.max_us,
                cal.inverted,

            ))
        };

        WallEBody::new(
            make_ch(self.head_rotation),
            make_ch(self.neck_top),
            make_ch(self.neck_bot),
            make_ch(self.eye_left),
            make_ch(self.eye_right),
            make_ch(self.arm_left),
            make_ch(self.arm_right),
            telemetry,
        )
    }
}
