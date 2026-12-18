use anyhow::{anyhow, Result};
use embedded_graphics::{
    mono_font::{ascii::FONT_5X8, ascii::FONT_6X10, MonoTextStyleBuilder},
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{Line, PrimitiveStyle, Rectangle},
    text::{Baseline, Text},
};
use esp_idf_hal::i2c::I2cDriver;
use crate::actuators::pca9685_servo::SharedI2c;
use ssd1306::{mode::BufferedGraphicsMode, prelude::*, I2CDisplayInterface, Ssd1306};

use crate::diag::telemetry::TelemetryState;
use crate::display::DiagnosticsDisplay;

/// Concrete 0.96" 128x64 I2C SSD1306 Operator HUD implementation of `DiagnosticsDisplay`.
pub struct Ssd1306Display {
    display: Ssd1306<
        I2CInterface<SharedI2c>,
        DisplaySize128x64,
        BufferedGraphicsMode<DisplaySize128x64>,
    >,
}

impl Ssd1306Display {
    pub fn new(i2c: SharedI2c) -> Self {
        let interface = I2CDisplayInterface::new(i2c);
        let display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
            .into_buffered_graphics_mode();

        Self { display }
    }

    /// Draws WALL-E's 10-segment solar charge meter + 3S LiPo voltage across y = 14..27.
    fn draw_solar_meter(&mut self, charge_pct: u8, volts: f32) -> Result<()> {
        let clamped = charge_pct.min(100);
        let active_bars = ((clamped as u16 * 10 + 50) / 100).min(10) as i32;

        let label_style = MonoTextStyleBuilder::new()
            .font(&FONT_5X8)
            .text_color(BinaryColor::On)
            .build();

        // 10 discrete solar cells on the left (x = 0..78)
        let bar_y = 14;
        let bar_w = 6;
        let bar_h = 12;
        let step_x = 8;

        let outline = PrimitiveStyle::with_stroke(BinaryColor::On, 1);
        let filled = PrimitiveStyle::with_fill(BinaryColor::On);

        for i in 0..10 {
            let x = i * step_x;
            let rect = Rectangle::new(Point::new(x, bar_y), Size::new(bar_w as u32, bar_h as u32));
            if i < active_bars {
                rect.into_styled(filled)
                    .draw(&mut self.display)
                    .map_err(|e| anyhow!("Draw error: {:?}", e))?;
            } else {
                rect.into_styled(outline)
                    .draw(&mut self.display)
                    .map_err(|e| anyhow!("Draw error: {:?}", e))?;
            }
        }

        // Pack voltage & percentage stacked cleanly on the right (x = 83..127)
        let volt_str = format!("{:>4.1}V", volts);
        Text::with_baseline(&volt_str, Point::new(86, 13), label_style, Baseline::Top)
            .draw(&mut self.display)
            .map_err(|e| anyhow!("Draw error: {:?}", e))?;

        let pct_str = format!("{:>3}%", clamped);
        Text::with_baseline(&pct_str, Point::new(91, 21), label_style, Baseline::Top)
            .draw(&mut self.display)
            .map_err(|e| anyhow!("Draw error: {:?}", e))?;

        Ok(())
    }

    /// Draws center-zero bidirectional horizontal bars for Left and Right tread throttles.
    fn draw_tread_bars(&mut self, left: f32, right: f32) -> Result<()> {
        let small_style = MonoTextStyleBuilder::new()
            .font(&FONT_5X8)
            .text_color(BinaryColor::On)
            .build();

        let items = [("L", left, 47), ("R", right, 56)];

        for (label, throttle, y) in items {
            Text::with_baseline(label, Point::new(0, y), small_style, Baseline::Top)
                .draw(&mut self.display)
                .map_err(|e| anyhow!("Draw error: {:?}", e))?;

            // Track box: x = 10..100 (90px wide, center = 55)
            let box_x = 10;
            let box_w = 90;
            let center_x = box_x + (box_w / 2);

            Rectangle::new(Point::new(box_x, y), Size::new(box_w as u32, 7))
                .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
                .draw(&mut self.display)
                .map_err(|e| anyhow!("Draw error: {:?}", e))?;

            // Center zero tick
            Line::new(Point::new(center_x, y), Point::new(center_x, y + 6))
                .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
                .draw(&mut self.display)
                .map_err(|e| anyhow!("Draw error: {:?}", e))?;

            let clamped = throttle.clamp(-1.0, 1.0);
            let half_span = (box_w / 2 - 2) as f32;
            let bar_px = (clamped.abs() * half_span).round() as i32;

            if bar_px > 0 {
                let fill_x = if clamped > 0.0 {
                    center_x + 1
                } else {
                    center_x - bar_px
                };
                Rectangle::new(Point::new(fill_x, y + 2), Size::new(bar_px as u32, 3))
                    .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
                    .draw(&mut self.display)
                    .map_err(|e| anyhow!("Draw error: {:?}", e))?;
            }

            let pct = format!("{:+4.0}%", clamped * 100.0);
            Text::with_baseline(&pct, Point::new(103, y), small_style, Baseline::Top)
                .draw(&mut self.display)
                .map_err(|e| anyhow!("Draw error: {:?}", e))?;
        }

        Ok(())
    }
}

impl DiagnosticsDisplay for Ssd1306Display {
    type Error = anyhow::Error;

    fn init(&mut self) -> Result<(), Self::Error> {
        self.display
            .init()
            .map_err(|e| anyhow!("SSD1306 OLED init failed: {:?}", e))?;
        self.display.clear_buffer();
        self.display
            .flush()
            .map_err(|e| anyhow!("SSD1306 initial flush failed: {:?}", e))?;
        Ok(())
    }

    fn render(&mut self, state: &TelemetryState) -> Result<(), Self::Error> {
        self.display.clear_buffer();

        // 1. Top Status Bar: Brand + Subsystem Link Health
        Rectangle::new(Point::new(0, 0), Size::new(128, 11))
            .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
            .draw(&mut self.display)
            .map_err(|e| anyhow!("Draw error: {:?}", e))?;

        let banner_style = MonoTextStyleBuilder::new()
            .font(&FONT_6X10)
            .text_color(BinaryColor::Off)
            .build();

        let m_stat = if state.maestro_ok { "OK" } else { "ER" };
        let d_stat = if state.drive_armed { "ARM" } else { "SAF" };
        let header = format!("WALL-E [M:{}|{}]", m_stat, d_stat);
        Text::with_baseline(&header, Point::new(2, 1), banner_style, Baseline::Top)
            .draw(&mut self.display)
            .map_err(|e| anyhow!("Draw error: {:?}", e))?;

        // 2. Solar Charge Meter + 3S LiPo Voltage
        self.draw_solar_meter(state.charge_pct, state.battery_volts)?;

        Line::new(Point::new(0, 30), Point::new(127, 30))
            .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
            .draw(&mut self.display)
            .map_err(|e| anyhow!("Draw error: {:?}", e))?;

        // 3. Active Behavior / Pose
        let body_style = MonoTextStyleBuilder::new()
            .font(&FONT_6X10)
            .text_color(BinaryColor::On)
            .build();

        let pose_line = format!("MODE: {}", state.active_pose);
        Text::with_baseline(&pose_line, Point::new(0, 33), body_style, Baseline::Top)
            .draw(&mut self.display)
            .map_err(|e| anyhow!("Draw error: {:?}", e))?;

        // 4. Priority Fault Alert OR Live Tread Power Bars
        if let Some(ref fault_msg) = state.active_fault {
            Rectangle::new(Point::new(0, 46), Size::new(128, 18))
                .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
                .draw(&mut self.display)
                .map_err(|e| anyhow!("Draw error: {:?}", e))?;

            let alert_text = format!("! {}", fault_msg);
            Text::with_baseline(&alert_text, Point::new(3, 50), banner_style, Baseline::Top)
                .draw(&mut self.display)
                .map_err(|e| anyhow!("Draw error: {:?}", e))?;
        } else {
            self.draw_tread_bars(state.tread_left, state.tread_right)?;
        }

        self.display
            .flush()
            .map_err(|e| anyhow!("SSD1306 flush error: {:?}", e))?;

        Ok(())
    }
}
