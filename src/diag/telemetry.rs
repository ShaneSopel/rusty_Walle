#[derive(Clone, Debug)]
pub struct TelemetryState {
    // Power & Solar Meter
    pub battery_volts: f32, // e.g., 11.4V (3S LiPo: 9.6V empty -> 12.6V full)
    pub charge_pct: u8,     // 0..=100% mapped from 3S LiPo curve

    // Subsystem Health & Safety
    pub maestro_ok: bool,             // UART1 Pololu Maestro link status
    pub drive_armed: bool,            // Safety interlock: false = treads locked/coasting
    pub active_fault: Option<String>, // e.g., Some("MAESTRO TIMEOUT")

    // Operator Mode & Behavior
    pub active_pose: &'static str, // e.g., "IDLE", "CURIOUS", "WAVE"

    // Live Drivetrain Output (-1.0..=1.0)
    pub tread_left: f32,
    pub tread_right: f32,

    // Upper-Body Joint Targets (kept for serial/debug telemetry)
    pub head_yaw: f32,
    pub neck_top: f32,
    pub neck_bot: f32,
    pub eye_l: f32,
    pub eye_r: f32,
    pub arm_l: f32,
    pub arm_r: f32,
}

impl Default for TelemetryState {
    fn default() -> Self {
        Self {
            battery_volts: 11.4,
            charge_pct: 65,
            maestro_ok: false,
            drive_armed: false,
            active_fault: None,
            active_pose: "BOOT",
            tread_left: 0.0,
            tread_right: 0.0,
            head_yaw: 0.5,
            neck_top: 0.5,
            neck_bot: 0.5,
            eye_l: 0.5,
            eye_r: 0.5,
            arm_l: 0.5,
            arm_r: 0.5,
        }
    }
}

impl TelemetryState {
    /// Helper to convert a 3S LiPo pack voltage (9.6V..=12.6V) into 0..=100%.
    pub fn set_battery_voltage(&mut self, volts: f32) {
        self.battery_volts = volts;
        let pct = ((volts - 9.6) / (12.6 - 9.6) * 100.0).clamp(0.0, 100.0);
        self.charge_pct = pct.round() as u8;
    }
}
