use esp_idf_hal::sys::EspError;
use std::sync::{Arc, Mutex};

use crate::actuators::ServoActuator;
use crate::diag::TelemetryState;

pub type Joint = Box<dyn ServoActuator<Error = EspError> + Send>;

pub struct WallEBody {
    pub head_rotation: Joint,
    pub neck_top: Joint,
    pub neck_bottom: Joint,
    pub eye_left: Joint,
    pub eye_right: Joint,
    pub arm_left: Joint,
    pub arm_right: Joint,
    telemetry: Arc<Mutex<TelemetryState>>,
}

impl WallEBody {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        head_rotation: Joint,
        neck_top: Joint,
        neck_bottom: Joint,
        eye_left: Joint,
        eye_right: Joint,
        arm_left: Joint,
        arm_right: Joint,
        telemetry: Arc<Mutex<TelemetryState>>,
    ) -> Self {
        Self {
            head_rotation,
            neck_top,
            neck_bottom,
            eye_left,
            eye_right,
            arm_left,
            arm_right,
            telemetry,
        }
    }

    pub fn home_all(&mut self) -> Result<(), EspError> {
        let telemetry = self.telemetry.clone();
        for joint in self.all_joints_mut() {
            joint
                .set_speed(40)
                .inspect_err(|_| Self::flag_servo_fault(&telemetry, "SERVO SPEED ERR"))?;
            joint
                .set_accel(20)
                .inspect_err(|_| Self::flag_servo_fault(&telemetry, "SERVO ACCEL ERR"))?;
            joint
                .set_position(0.5)
                .inspect_err(|_| Self::flag_servo_fault(&telemetry, "HOME POS ERR"))?;
        }

        let mut t = self.telemetry.lock().unwrap();
        t.active_pose = "HOME ALL";
        t.maestro_ok = true;
        Ok(())
    }

    pub fn look_at(&mut self, yaw: f32, pitch_top: f32, pitch_bot: f32) -> Result<(), EspError> {
        let yaw = yaw.clamp(0.0, 1.0);
        let pitch_top = pitch_top.clamp(0.0, 1.0);
        let pitch_bot = pitch_bot.clamp(0.0, 1.0);

        self.head_rotation
            .set_position(yaw)
            .inspect_err(|_| Self::flag_servo_fault(&self.telemetry, "HEAD YAW ERR"))?;
        self.neck_top
            .set_position(pitch_top)
            .inspect_err(|_| Self::flag_servo_fault(&self.telemetry, "NECK TOP ERR"))?;
        self.neck_bottom
            .set_position(pitch_bot)
            .inspect_err(|_| Self::flag_servo_fault(&self.telemetry, "NECK BOT ERR"))?;

        let mut t = self.telemetry.lock().unwrap();
        t.active_pose = "LOOK AT";
        t.maestro_ok = true;
        Ok(())
    }

    pub fn set_eyes(&mut self, left: f32, right: f32) -> Result<(), EspError> {
        let left = left.clamp(0.0, 1.0);
        let right = right.clamp(0.0, 1.0);

        self.eye_left
            .set_position(left)
            .inspect_err(|_| Self::flag_servo_fault(&self.telemetry, "EYE L ERR"))?;
        self.eye_right
            .set_position(right)
            .inspect_err(|_| Self::flag_servo_fault(&self.telemetry, "EYE R ERR"))?;

        let mut t = self.telemetry.lock().unwrap();
        t.active_pose = "TILT EYES";
        t.maestro_ok = true;
        Ok(())
    }

    pub fn set_arms(&mut self, left: f32, right: f32) -> Result<(), EspError> {
        let left = left.clamp(0.0, 1.0);
        let right = right.clamp(0.0, 1.0);

        self.arm_left
            .set_position(left)
            .inspect_err(|_| Self::flag_servo_fault(&self.telemetry, "ARM L ERR"))?;
        self.arm_right
            .set_position(right)
            .inspect_err(|_| Self::flag_servo_fault(&self.telemetry, "ARM R ERR"))?;

        let mut t = self.telemetry.lock().unwrap();
        t.active_pose = "ARM MOVE";
        t.maestro_ok = true;
        Ok(())
    }

    pub fn limp_all(&mut self) -> Result<(), EspError> {
        let telemetry = self.telemetry.clone();
        for joint in self.all_joints_mut() {
            joint
                .limp()
                .inspect_err(|_| Self::flag_servo_fault(&telemetry, "LIMP ERR"))?;
        }
        self.telemetry.lock().unwrap().active_pose = "LIMP / RELAXED";
        Ok(())
    }

    fn flag_servo_fault(telemetry: &Arc<Mutex<TelemetryState>>, msg: &'static str) {
        let mut t = telemetry.lock().unwrap();
        t.maestro_ok = false;
        t.active_fault = Some(msg.to_string());
    }

    fn all_joints_mut(&mut self) -> [&mut Joint; 7] {
        [
            &mut self.head_rotation,
            &mut self.neck_top,
            &mut self.neck_bottom,
            &mut self.eye_left,
            &mut self.eye_right,
            &mut self.arm_left,
            &mut self.arm_right,
        ]
    }
}
