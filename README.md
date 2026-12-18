# rusty_Walle 🤖 (`SW@GL0RD WALL-E`)

Embedded Rust robotics firmware running on **ESP32 + FreeRTOS** (`esp-idf-hal` / `esp-idf-svc`) to control a 3D-printed **WALL-E** robot (based on chillibasket's WALL-E v3.0 mechanical design).

Built around a **hardware-agnostic, trait-based systems architecture** that decouples anatomical robot poses, expressions, and live HUD diagnostics from underlying PWM/UART actuator controllers, SPI displays, and DC motor drivers.

---

## 🏗️ Software & Systems Architecture
**Runtime & Stack:** `std`-enabled Rust on **ESP-IDF / FreeRTOS** (`esp-idf-hal` `0.46+`, `esp-idf-svc`), deterministic task scheduling, and thread-safe shared bus/state access (`Arc<Mutex<...>>`).
* **Hardware Abstraction Layer (`src/actuators/`):**
  * **`ServoActuator` Trait (`mod.rs`):** Unified interface (`set_position(0.0..=1.0)`, `set_speed`, `set_accel`, `limp`) shared across heterogeneous servo backends.
  * **`MaestroBus` & `MaestroChannel` (`pololu_servo.rs`):** Thread-safe UART driver (`115,200` baud, Compact Serial Protocol with `0xAA` auto-baud initialization) controlling 6 upper-body servos with hardware trapezoidal speed/acceleration profiling.
  * **`LedcServo` (`ledc_servo.rs`):** Static-lifetime (`'static`) ESP32 LEDC PWM driver (`50 Hz`, 14-bit duty resolution) with fail-safe `Drop` guard driving the 7th servo channel directly from the microcontroller.
  * **`Tb67h450Motor` (`tb67h450.rs`):** `DcMotors` trait implementation (`20 kHz` LEDC PWM) for dual onboard Toshiba TB67H450FNG H-bridge tread drivers.
* **Drivetrain & Kinematics (`src/drivetrain/`):**
  * **`TankDrive` (`mod.rs`):** Differential skid-steer mixer converting normalized forward throttle and arcade turn commands into left/right tread outputs with speed scaling and telemetry reporting.
* **Appendage & Kinematic Layer (`src/appendage_controller/`):**
  * **`WallEBody` (`body.rs`):** High-level anatomical joint controller (`head_rotation`, `neck_top`, `neck_bottom`, `eye_left`, `eye_right`, `arm_left`, `arm_right`) storing `Box<dyn ServoActuator + Send>` and automatically updating `Arc<Mutex<TelemetryState>>` on every pose command.
  * **`WallEMap` & `JointConfig` (`mapping.rs`):** Centralized per-joint calibration (`channel`, `min_us`, `max_us`, `inverted`) across both Pololu Maestro channels (`0..=5`) and ESP32 LEDC (`GPIO 25`).
* **Diagnostics & Display Subsystem (`src/display/` & `src/diag/`):**
  * **`DiagnosticsDisplay` Trait (`display/mod.rs`) & `Ssd1306Display` (`display/ssd3106_oled.rs`):** Hardware-abstracted `I2C0` OLED renderer configured for the **0.96" SSD1306 (`128 × 64`)** monochrome display (`embedded-graphics`).
  * **Background Telemetry Task (`diag/mod.rs` & `telemetry.rs`):** Non-blocking FreeRTOS task (`10 Hz` refresh) rendering the `SW@GL0RD WALL-E` header, 3S LiPo battery voltage & solar charge meter, subsystem health badges (`[M:OK|SAF]`), active pose banner, live tread power bars, and active fault alerts without stalling servo control loops.

---

## 📁 Repository Structure

```text
src/
├── main.rs                      # Peripheral setup, I2C/UART init, & main control loop
├── actuators/                   # Hardware-agnostic actuator traits & drivers
│   ├── mod.rs                   # ServoActuator & DcMotors traits + driver re-exports
│   ├── pololu_servo.rs          # Thread-safe MaestroBus (Arc<Mutex>) & MaestroChannel
│   ├── ledc_servo.rs            # ESP32 50 Hz LEDC PWM servo driver ('static)
│   └── tb67h450.rs              # Toshiba TB67H450FNG 20 kHz H-bridge DC motor driver
├── drivetrain/                  # Differential tread kinematics & motor mixing
│   └── mod.rs                   # TankDrive differential mixer & speed scaling
├── appendage_controller/        # Anatomical robot kinematics & calibration
│   ├── mod.rs
│   ├── body.rs                  # WallEBody (7 Send-safe joints + live TelemetryState updates)
│   └── mapping.rs               # WallEMap & JointConfig central calibration table
├── display/                     # Hardware display abstraction & drivers
│   ├── mod.rs                   # DiagnosticsDisplay trait
│   └── ssd3106_oled.rs          # 0.96" SSD1306 I2C OLED renderer (128x64)
└── diag/                        # Non-blocking background telemetry subsystem
    ├── mod.rs                   # FreeRTOS HUD task spawner (10 Hz refresh)
    └── telemetry.rs             # Shared TelemetryState struct & fault flags
```
---

## 🔧 Hardware Bill of Materials (BOM) & Pinout

| Subsystem | Component | Exact Model / Spec | Interface / Notes |
| :--- | :--- | :--- | :--- |
| **Compute / MCU** | Emakefun Maker-ESP32 | Dual-core Xtensa LX6, FreeRTOS, onboard H-bridges | Powered at `11.1V` via green `VIN` / `GND` screw terminals; `IO` slide switches set to **`IO`** |
| **Servo Driver:** | Dorhea PCA9685 16-Channel | 12-Bit I2C PWM Driver (`0x40`, 50 Hz) |
| **Upper-Body Actuators** | 7x MG90S Micro Servos | Metal-gear micro servos | Channels `0–5` on Pololu Maestro; LEDC `Ch0` (`arm_right`) on `GPIO 25` |
| **Diagnostics HUD** | 0.96" SSD1306 I2C OLED | `I2C0` (`400 kHz`), `128 × 64` Monochrome OLED | Compact chest bezel fitment (`3.3V` power, `GPIO 21` SDA, `GPIO 22` SCL) |
| **Drive Motors** | 2x 12V Geared DC Tread Motors | **Copkim JGB37-520** (`12V 100RPM`, 37mm, Eccentric 6mm D-Shaft) | Driven via Maker-ESP32 onboard Toshiba `TB67H450FNG` H-bridges (remove L-bracket for pod mount) |
| **Battery Source** | 3S LiPo Battery Pack | Zeee `11.1V` (`3S`, `Deans T-Plug`) + 14 AWG Female Deans Pigtail | Bench testing with `5500mAh` 80C pack (compact `2200mAh` 3S shorty pack for final torso closure) |
| **Circuit Protection** | Inline Blade Fuse Holder | 16 AWG Inline ATM Mini Fuse Holder w/ **10A Fuse** | Spliced inline on the main `+11.1V` red battery lead before the cutoff switch |
| **Main Power Cutoff** | Heavy-Duty Toggle Switch | 2-Pin SPST Toggle Switch (`15A 12V DC`) | Breaks/connects the `+11.1V` rail downstream of the 10A inline fuse |
| **Power Distribution** | XHF Lever Wire Connectors | 30-Pc Lever Nut Assortment (`28–12 AWG`, 2/3/5-port) | **1× 3-Port** splits `+11.1V` to Maker-ESP32 & buck converter; **1× 5-Port** forms the Star `GND` hub |
| **5V Servo Regulator** | Step-Down Buck Converter | **UCTRONICS U6223** (`9–36V` In $\rightarrow$ `5.2V / 6A` Out) | Screw-terminal buck module supplying isolated `5.2V` to Maestro `VSRV`/`VIN` and 7th servo |
| **Chassis** | 3D-Printed WALL-E v3.0 | Chillibasket WALL-E v3.0 STL set | Printed in PLA on Bambu Lab P2S |

### Power Distribution & Control Schematic

![WALL-E Power and Control Wiring Diagram](images/BOM.jpeg)

### Maker-ESP32 Wiring Map
> **Hardware Note:** On the Emakefun Maker-ESP32, ensure the onboard Motor/IO slide switches are set to **`IO`** so `GPIO 14`, `GPIO 15`, and `GPIO 17` operate as standard digital GPIOs.

| Peripheral | Signal | Maker-ESP32 Pin | Notes |
| :--- | :--- | :--- | :--- |
| **Shared I2C SDA** | `GPIO 21` | Shared between SSD1306 (`0x3C`) and PCA9685 (`0x40`) |
| **Shared I2C SCL** | `GPIO 22` | Shared between SSD1306 (`0x3C`) and PCA9685 (`0x40`) |
| **Tread Motor A (`M1`/`M2`)** | Onboard `TB67H450FNG` A | Set board slide switches to `MOTOR` (`11.1V` PWM) |
| **Tread Motor B (`M3`/`M4`)** | Onboard `TB67H450FNG` B | Set board slide switches to `MOTOR` (`11.1V` PWM) |
| **Right Arm Servo** | `PWM` Signal | `GPIO 25` | 50 Hz `LEDC` (`Timer0` / `Ch0`) |
| **SSD1306 OLED** | `VCC` | `3.3V` | Logic power |
| **SSD1306 OLED** | `GND` | `GND` | Common ground across ESP32, Maestro & OLED |
| **SSD1306 OLED** | `SDA` | `GPIO 21` | `I2C0` Data (`400 kHz`) |
| **SSD1306 OLED** | `SCL` | `GPIO 22` | `I2C0` Clock (`400 kHz`) |

### Dorhea PCA9685 Servo Channel Map (`0x40`, 50 Hz)

| Channel | Joint Name | Mechanical Function |
| :--- | :--- | :--- |
| `Ch 0` | `head_pan` | Left / right head rotation |
| `Ch 1` | `neck_top` | Upper neck pitch |
| `Ch 2` | `neck_bottom` | Lower neck lift / pitch |
| `Ch 3` | `eye_left` | Left eye tilt |
| `Ch 4` | `eye_right` | Right eye tilt |
| `Ch 5` | `arm_left` | Left arm elevation |
| `Ch 6` | `arm_right` | Right arm elevation |
| `Ch 7–15` | *Spare* | Available for future brow / hand / accessory servos |

---

## 🚀 Build & Flash

1. **Source the ESP-IDF / Rust Xtensa environment:**
   ```bash
   . ~/export-esp.sh
   ```
2. **Build and flash to the Maker-ESP32:**
   ```bash
   cargo run --release
   ```

---

## 📝 Architecture & Hardware Change Log

* **Replaced 1.8" ST7735 SPI TFT with 0.96" SSD1306 I2C OLED (`128 × 64`):**
  * **Why:** The 1.8" ST7735 PCB module was physically too large to fit cleanly inside the chillibasket WALL-E v3.0 chest display bezel without interfering with internal servo linkages and wiring. Switching to the compact 0.96" SSD1306 OLED fits the front chest cutout natively, reduces display wiring from 7 pins (SPI + CS/DC/RST/BLK) down to 4 pins (`VCC`, `GND`, `SDA`, `SCL`), and frees up `GPIO 12`, `GPIO 14`, `GPIO 15`, `GPIO 17`, and `GPIO 26` for H-bridge tread motor control and future sensors.
  * **Software Impact:** Removed the ST7735 SPI driver and rewrote the HUD renderer in `src/display/ssd3106_oled.rs` behind the existing `DiagnosticsDisplay` trait, proving out the hardware-agnostic display boundary without altering `WallEBody` or main control logic.
* **Upgraded `TelemetryState` & Operator HUD Layout:**
  * **Why:** Needed real-time situational awareness for battery safety, servo bus health, and drive state on a compact `128 × 64` viewport.
  * **Software Impact:** Expanded `TelemetryState` to track 3S LiPo battery voltage, solar charge bars, subsystem health flags (`[M:OK|SAF]`), active pose status, live left/right tread throttle bars, and active fault banners.
* **Refactored Hardware Drivers to `'static` Peripheral Ownership & `Send` Thread Safety:**
  * **Why:** Carrying peripheral lifetimes (`<'d>`) across `LedcServo`, `Ssd1306Display`, and `Tb67h450Motor` prevented moving drivers cleanly into background FreeRTOS tasks (`std::thread::spawn`).
  * **Software Impact:** Rewrote hardware drivers to own `'static` peripherals, added `Send` bounds to `WallEBody` joints (`Box<dyn ServoActuator + Send>`), and added a fail-safe `Drop` implementation to `LedcServo` so PWM output de-energizes cleanly on shutdown.
* **Unified Per-Joint Calibration in `WallEMap` (`JointConfig`):**
  * **Why:** Right arm calibration (`arm_right_cal`) was previously stored as a separate tuple outside the main joint mapping, duplicating calibration handling in `main.rs`.
  * **Software Impact:** Standardized all 7 upper-body joints (Maestro channels `0..=5` and ESP32 LEDC `Ch0` on `GPIO 25`) under `JointConfig { channel, min_us, max_us, inverted }` inside `WallEMap`.
* **Added `Tb67h450Motor` & `TankDrive` Drivetrain Architecture (`src/actuators/tb67h450.rs`, `src/drivetrain/mod.rs`):**
  * **Why:** Separated reusable hardware-level H-bridge PWM control (`20 kHz` LEDC `IN1`/`IN2` driving `DcMotors`) from WALL-E-specific differential skid-steer mixing (`TankDrive`).
- **Replaced Pololu Micro Maestro with Dorhea PCA9685:** Consolidated all 7 MG90S servos onto a single `$6` 16-channel I2C PWM driver (`0x40`), eliminating UART1 wiring and freeing `GPIO 18` and `GPIO 25`.
- **Shared `I2C0` Bus Architecture:** Unified the 0.96" SSD1306 OLED (`0x3C`) and PCA9685 (`0x40`) onto `GPIO 21`/`22` via `embedded_hal_bus::i2c::CriticalSectionDevice` with `'static` ownership.


---

## ✅ Systems Engineering & Integration Status

- [x] **End-to-End UART Servo Control:** Verified Compact Serial Protocol framing, `0xAA` auto-baud handshake, speed/acceleration profiling, and physical MG90S actuation across all 6 Pololu Maestro channels (`0..=5`).
- [x] **Direct ESP32 LEDC Servo Driver:** Implemented and bench-verified 50 Hz 14-bit `LedcServo` on `GPIO 25` conforming to `ServoActuator`.
- [x] **Split Power Rail Validation:** Verified external servo power injection (`VSRV`/`BAT`) with common ground isolation to prevent MCU brownouts.
- [x] **Appendage Controller & Calibration Integration:** Bound calibrated `WallEMap` channels into `WallEBody` (`home_all`, `look_at`, `set_eyes`, `set_arms`, `limp_all`) with automatic `TelemetryState` synchronization.
- [x] **Front Chassis Diagnostics & Charge-Meter Display (`ST7735`):** Implemented `DiagnosticsDisplay` trait, `St7735Display` (`160 × 128` Landscape), and non-blocking FreeRTOS telemetry rendering (`SW@GL0RD WALL-E` banner, 10-bar solar charge meter, live joint/bus status).
- [ ] **Tread Drive & Differential Kinematics:** Complete `tb67h450.rs` (`20 kHz` LEDC PWM) and differential tread mixer.
- [ ] **Full Chassis Assembly & Wiring Harness:** Final mechanical horn indexing at `0.5` neutral home, chest display bezel mount, and internal harness routing.

---

## 🔭 Future Work & Subsystem Roadmap

* **Eye Vision System (Binocular / Eye Cameras):**
  * Integrate compact camera modules inside WALL-E's eye housings for live video streaming, face/object tracking, and closed-loop head/eye pan-tilt tracking via `WallEBody`.
* **Audio & Sound Effects Subsystem (MP3 / I2S Audio):**
  * Add an MP3 playback module (e.g., DFPlayer Mini over UART or an I2S DAC/amplifier) triggered asynchronously from FreeRTOS tasks to play WALL-E vocalizations, startup chimes, and servo/motor sound effects synchronized with expressions.
* **Wireless Telemetry & Remote Control (LoRa / ESP-NOW):**
  * Integrate wireless link (Heltec V3 LoRa / ESP-NOW) for remote teleoperation, pose triggering, and battery voltage telemetry.