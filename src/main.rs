mod actuators;
mod appendage_controller;
mod diag;
mod display;

use std::cell::RefCell;
use std::sync::{Arc, Mutex};

use critical_section::Mutex as CsMutex;
use embedded_hal_bus::i2c::CriticalSectionDevice;
use esp_idf_hal::delay::FreeRtos;
use esp_idf_svc::hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::units::Hertz;
use crate::display::ssd1306_oled::Ssd1306Display;

use crate::actuators::pca9685_servo::init_pca9685;
use crate::actuators::ServoActuator;
use crate::appendage_controller::WallEMap;
use diag::{spawn_diagnostics_task, TelemetryState};

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let peripherals = Peripherals::take()?;

    // 1. Shared I2C0 bus (GPIO 21 = SDA, GPIO 22 = SCL) at 400 kHz
    let i2c_config = I2cConfig::new().baudrate(Hertz(400_000));
    let i2c = I2cDriver::new(
        peripherals.i2c0,
        peripherals.pins.gpio21, // SDA
        peripherals.pins.gpio22, // SCL
        &i2c_config,
    )?;

    // Leak into a 'static critical-section mutex so both devices get 'static handles
    let i2c_bus: &'static CsMutex<RefCell<I2cDriver<'static>>> =
        Box::leak(Box::new(CsMutex::new(RefCell::new(i2c))));

    let oled_dev = CriticalSectionDevice::new(i2c_bus);
    let pca_dev = CriticalSectionDevice::new(i2c_bus);

    // 2. Initialize 0.96" SSD1306 OLED (0x3C) and diagnostics task
    let oled = Ssd1306Display::new(oled_dev);
    let telemetry = Arc::new(Mutex::new(TelemetryState::default()));
    spawn_diagnostics_task(Box::new(oled), Arc::clone(&telemetry), 100);
    println!("WALL-E Project: Shared I2C0 OLED Initialized. Starting Tasks...");

    // 3. Initialize Dorhea PCA9685 (0x40, 50 Hz)
    FreeRtos::delay_ms(50);
    let pca = init_pca9685(pca_dev)
        .map_err(|e| anyhow::anyhow!("PCA9685 init failed: {:?}", e))?;
    telemetry.lock().unwrap().maestro_ok = true; // rename field to pca_ok if updated in TelemetryState
    FreeRtos::delay_ms(10);

    // 4. Build WALL-E body (all 7 joints mapped to PCA9685 Ch 0..=6)
    let map = WallEMap::default();
    let mut walle = map.build_body(pca, Arc::clone(&telemetry));

    log::info!("WALL-E initialized. Starting diagnostic sweep...");

    loop {
        // Home all joints
        walle.home_all()?;
        {
            let mut t = telemetry.lock().unwrap();
            t.active_pose = "HOME ALL";
            t.head_yaw = 0.5;
            t.neck_top = 0.5;
            t.neck_bot = 0.5;
            t.eye_l = 0.5;
            t.eye_r = 0.5;
            t.arm_l = 0.5;
            t.arm_r = 0.5;
        }
        FreeRtos::delay_ms(1200);

        for pos in [0.2_f32, 0.8_f32, 0.5_f32] {
            walle.head_rotation.set_position(pos)?;
            {
                let mut t = telemetry.lock().unwrap();
                t.active_pose = "HEAD SCAN";
                t.head_yaw = pos;
            }
            FreeRtos::delay_ms(900);
        }

        for pos in [0.1_f32, 0.9_f32, 0.5_f32] {
            walle.arm_right.set_position(pos)?;
            {
                let mut t = telemetry.lock().unwrap();
                t.active_pose = "ARM R TEST";
                t.arm_r = pos;
            }
            FreeRtos::delay_ms(900);
        }

        println!("Runnin on dunkin");
    }
}