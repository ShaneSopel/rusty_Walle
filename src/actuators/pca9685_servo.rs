use core::cell::RefCell;
use critical_section::Mutex;
use embedded_hal_bus::i2c::CriticalSectionDevice;
use esp_idf_hal::i2c::{I2cDriver, I2cError};
use pwm_pca9685::{Address, Channel, Pca9685};
use esp_idf_sys::EspError;
use esp_idf_hal::sys::ESP_FAIL;
use crate::ServoActuator;

pub type SharedI2c = CriticalSectionDevice<'static, I2cDriver<'static>>;
pub type PcaDriver = Pca9685<SharedI2c>;

//converts PW in micro secs to 12 bit PCA9685 ticks
// 50HZ period = 20,000 micro secs / 4096 ticks 4.88 us/tick
#[inline]
pub fn us_to_pca_ticks(pulse_us: u16) -> u16
{
    let clamped = pulse_us.clamp(500, 2500) as u32;
    ((clamped * 4096) / 20_000) as u16
}

// Initialize PCA9685 at defaul 0x40 addr and set PWM Freq to 50hz
pub fn init_pca9685(
    i2c_dev: SharedI2c,
) -> Result<&'static Mutex<RefCell<PcaDriver>>, pwm_pca9685::Error<I2cError>> 
{
    let mut pca = Pca9685::new(i2c_dev, Address::default())?;
    pca.set_prescale(121)?;
    pca.enable()?;

    let leaked: &'static Mutex<RefCell<PcaDriver>> =
    Box::leak(Box::new(Mutex::new(RefCell::new(pca))));
    Ok(leaked)
}

pub struct Pca9685Servo {
    driver: &'static Mutex<RefCell<PcaDriver>>,
    channel: Channel,
    min_us: u16,
    max_us: u16,
    inverted: bool,
}

impl Pca9685Servo {
    pub const fn new(
        driver: &'static Mutex<RefCell<PcaDriver>>,
        channel: Channel,
        min_us: u16,
        max_us: u16,
        inverted: bool,
    ) -> Self {
        Self { driver, channel, min_us, max_us, inverted, }
    }

    pub fn set_normalized(&mut self, position: f32) -> Result<(), ()> {
        let p = position.clamp(0.0, 1.0);
        let effective = if self.inverted {1.0 - p} else {p};
        let pulse_us = self.min_us as f32 + effective * (self.max_us.saturating_sub(self.min_us)) as f32;
        let off_ticks = us_to_pca_ticks(pulse_us as u16);

        critical_section::with(|cs| {
            let mut pca = self.driver.borrow_ref_mut(cs);
            pca.set_channel_on_off(self.channel, 0, off_ticks)
            .map_err(|_| ())
        })
    }

    pub fn release(&mut self) -> Result<(), ()> {
        critical_section::with(|cs| {
            let mut pca = self.driver.borrow_ref_mut(cs);
            pca.set_channel_full_off(self.channel).map_err(|_| ())
        })
    }

}

impl ServoActuator for Pca9685Servo {
    type Error = EspError;

    fn set_position(&mut self, position: f32) -> Result<(), Self::Error> {
        self.set_normalized(position)
            .map_err(|_| EspError::from_non_zero(ESP_FAIL.try_into().unwrap()))
    }

    fn set_speed(&mut self, _speed: u16) -> Result<(), Self::Error> {
        Ok(())
    }

    fn set_accel(&mut self, _accel: u16) -> Result<(), Self::Error> {
        Ok(())
    }

    fn limp(&mut self) -> Result<(), Self::Error> {
        self.release()
            .map_err(|_| EspError::from_non_zero(ESP_FAIL.try_into().unwrap()))
    }
}

