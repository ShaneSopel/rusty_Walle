use std::sync::{Arc, Mutex};

use super::WallEBody;
use crate::actuators::{
    ledc_servo::LedcServo,
    pololu_servo::{MaestroBus, MaestroChannel},
};
use crate::appendage_controller::body::Joint;
use crate::diag::TelemetryState;

#[derive(Clone, Copy, Debug)]
pub struct JointConfig {
    pub channel: u8,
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
    pub head_rotation: JointConfig,
    pub neck_top: JointConfig,
    pub neck_bot: JointConfig,
    pub eye_left: JointConfig,
    pub eye_right: JointConfig,
    pub arm_left: JointConfig,
    pub arm_right: JointConfig,
}

impl Default for WallEMap {
    fn default() -> Self {
        // Safe initial MG90S pulse bounds (1000..=2000 us) — tune per mechanical linkage
        Self {
            head_rotation: JointConfig::new(0, 1000, 2000, false),
            neck_top: JointConfig::new(1, 1000, 2000, false),
            neck_bot: JointConfig::new(2, 1000, 2000, false),
            eye_left: JointConfig::new(3, 1000, 2000, false),
            eye_right: JointConfig::new(4, 1000, 2000, true), // Mirrored eye linkage
            arm_left: JointConfig::new(5, 1000, 2000, false),
            arm_right: JointConfig::new(0, 1000, 2000, true),
        }
    }
}

impl WallEMap {
    pub fn build_body(
        &self,
        bus: &Arc<Mutex<MaestroBus>>,
        arm_right_servo: LedcServo,
        telemetry: Arc<Mutex<TelemetryState>>,
    ) -> WallEBody {
        let make_ch = |cfg: JointConfig| -> Joint {
            Box::new(MaestroChannel::new(
                Arc::clone(bus),
                cfg.channel,
                cfg.min_us,
                cfg.max_us,
                cfg.inverted,
            ))
        };

        WallEBody::new(
            make_ch(self.head_rotation),
            make_ch(self.neck_top),
            make_ch(self.neck_bot),
            make_ch(self.eye_left),
            make_ch(self.eye_right),
            make_ch(self.arm_left),
            Box::new(arm_right_servo),
            telemetry,
        )
    }
}
