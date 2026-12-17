use crate::actuators::DcMotors;

/// Differential tank-tread controller for WALL-E's left and right drive pods.
pub struct TankDrive<M: DcMotors> {
    left: M,
    right: M,
    max_speed_scale: f32,
}

impl<M: DcMotors> TankDrive<M> {
    /// Creates a new differential drivetrain.
    /// `max_speed_scale` (`0.0..=1.0`) caps maximum power (e.g. `0.4` for safe bench testing).
    pub fn new(left: M, right: M, max_speed_scale: f32) -> Self {
        Self {
            left,
            right,
            max_speed_scale: max_speed_scale.clamp(0.0, 1.0),
        }
    }

    /// Updates the maximum speed cap at runtime (`0.0..=1.0`).
    pub fn set_speed_scale(&mut self, scale: f32) {
        self.max_speed_scale = scale.clamp(0.0, 1.0);
    }

    /// Direct per-tread control (`-1.0..=1.0` each).
    pub fn set_treads(&mut self, left: f32, right: f32) -> Result<(), M::Error> {
        let l = left.clamp(-1.0, 1.0) * self.max_speed_scale;
        let r = right.clamp(-1.0, 1.0) * self.max_speed_scale;
        self.left.set_throttle(l)?;
        self.right.set_throttle(r)?;
        Ok(())
    }

    /// Arcade mixer (`throttle`: forward/back `-1.0..=1.0`, `turn`: right/left `-1.0..=1.0`).
    /// Preserves turning ratio when `|throttle| + |turn| > 1.0`.
    pub fn arcade_drive(&mut self, throttle: f32, turn: f32) -> Result<(), M::Error> {
        let t = throttle.clamp(-1.0, 1.0);
        let w = turn.clamp(-1.0, 1.0);

        let mut left = t + w;
        let mut right = t - w;

        let max_mag = left.abs().max(right.abs());
        if max_mag > 1.0 {
            left /= max_mag;
            right /= max_mag;
        }

        self.set_treads(left, right)
    }

    /// Cuts power to both treads (coast).
    pub fn coast_all(&mut self) -> Result<(), M::Error> {
        self.left.coast()?;
        self.right.coast()?;
        Ok(())
    }

    /// Engages dynamic short-braking on both treads.
    pub fn brake_all(&mut self) -> Result<(), M::Error> {
        self.left.brake()?;
        self.right.brake()?;
        Ok(())
    }
}