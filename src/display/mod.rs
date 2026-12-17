pub mod ssd1306_oled;
pub mod st7735;

pub use st7735::St7735Display;
pub use ssd1306_oled::Ssd1306Display;

use crate::diag::TelemetryState;

pub trait DiagnosticsDisplay: Send {
    type Error;

    fn init(&mut self) -> Result<(), Self::Error>;
    fn render(&mut self, state: &TelemetryState) -> Result<(), Self::Error>;
}
