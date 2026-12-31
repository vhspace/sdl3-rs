//! Accelerometers and gyroscopes that SDL exposes as devices of their own.
//!
//! The sensors built into a gamepad, as in PlayStation, Switch and Steam controllers, are read
//! through [`Gamepad`](crate::gamepad::Gamepad) instead (`sensor_set_enabled`,
//! `sensor_get_data`). Both use [`SensorType`] and the conventions below.
//!
//! Units used by SDL:
//! - Accelerometer is in m/s²
//! - Gyroscope is in radian per second
//!
//! Axis when holding the device:
//! - -x ... +x is left ... right
//! - -y ... +y is down ... up
//! - -z ... +z is forward ... backward
//!
//! Rotations uses the standard anti-clockwise direction around the corresponding axis from above:
//! - -x ... +x is pitch towards up
//! - -y ... +y is yaw from right to left
//! - -z ... +z is roll from right to left
//!
//! This module needs the `hidapi` feature.

use crate::sys;

use crate::common::IntegerOrSdlError;
use crate::get_error;
use crate::Error;
use crate::SensorSubsystem;
use libc::c_char;
use std::ffi::{c_int, CStr};
use sys::sensor::{SDL_GetSensorData, SDL_Sensor, SDL_SensorType};
use sys::stdinc::SDL_free;

type SensorId = sys::sensor::SDL_SensorID;

/// These methods need the `hidapi` feature.
impl SensorSubsystem {
    /// Get a list of currently connected sensors.
    #[doc(alias = "SDL_GetSensors")]
    pub fn num_sensors(&self) -> Result<Vec<SensorId>, Error> {
        let mut count: c_int = 0;
        let sensor_ids = unsafe { sys::sensor::SDL_GetSensors(&mut count) };

        if sensor_ids.is_null() {
            Err(get_error())
        } else {
            let ids = unsafe { std::slice::from_raw_parts(sensor_ids, count as usize) }.to_vec();
            unsafe { SDL_free(sensor_ids as *mut _) };
            Ok(ids)
        }
    }

    /// Attempt to open the sensor at index `sensor_id` and return it.
    #[doc(alias = "SDL_OpenSensor")]
    pub fn open(&self, sensor_id: SensorId) -> Result<Sensor, IntegerOrSdlError> {
        use crate::common::IntegerOrSdlError::*;

        let sensor = unsafe { sys::sensor::SDL_OpenSensor(sensor_id) };

        if sensor.is_null() {
            Err(SdlError(get_error()))
        } else {
            Ok(Sensor {
                subsystem: self.clone(),
                raw: sensor,
            })
        }
    }

    /// Force sensor update when not using the event loop
    #[inline]
    #[doc(alias = "SDL_UpdateSensors")]
    pub fn update(&self) {
        unsafe { sys::sensor::SDL_UpdateSensors() };
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SensorType {
    Unknown,
    Gyroscope,
    Accelerometer,
    AccelerometerLeft,
    AccelerometerRight,
    GyroscopeLeft,
    GyroscopeRight,
}

impl SensorType {
    pub fn from_ll(raw: i32) -> Self {
        match raw {
            x if x == SDL_SensorType::GYRO.0 => SensorType::Gyroscope,
            x if x == SDL_SensorType::ACCEL.0 => SensorType::Accelerometer,
            x if x == SDL_SensorType::ACCEL_L.0 => SensorType::AccelerometerLeft,
            x if x == SDL_SensorType::ACCEL_R.0 => SensorType::AccelerometerRight,
            x if x == SDL_SensorType::GYRO_L.0 => SensorType::GyroscopeLeft,
            x if x == SDL_SensorType::GYRO_R.0 => SensorType::GyroscopeRight,
            _ => SensorType::Unknown,
        }
    }
}

impl From<SensorType> for SDL_SensorType {
    fn from(sensor_type: SensorType) -> SDL_SensorType {
        match sensor_type {
            SensorType::Unknown => SDL_SensorType::UNKNOWN,
            SensorType::Gyroscope => SDL_SensorType::GYRO,
            SensorType::Accelerometer => SDL_SensorType::ACCEL,
            SensorType::AccelerometerLeft => SDL_SensorType::ACCEL_L,
            SensorType::AccelerometerRight => SDL_SensorType::ACCEL_R,
            SensorType::GyroscopeLeft => SDL_SensorType::GYRO_L,
            SensorType::GyroscopeRight => SDL_SensorType::GYRO_R,
        }
    }
}

/// Wrapper around the `SDL_Sensor` object
pub struct Sensor {
    subsystem: SensorSubsystem,
    raw: *mut SDL_Sensor,
}

impl Sensor {
    /// Returns the raw SDL_Sensor pointer.
    ///
    /// This can be used to call raw SDL functions that aren't wrapped by this crate.
    #[doc(alias = "SDL_Sensor")]
    pub fn raw(&self) -> *mut SDL_Sensor {
        self.raw
    }

    /// Creates a `Sensor` from a raw SDL_Sensor pointer.
    ///
    /// # Safety
    ///
    /// - `raw` must be a valid, non-null pointer to an `SDL_Sensor`
    /// - The pointer must not be owned by another wrapper (to avoid double-free)
    /// - The caller must ensure the pointer remains valid for the wrapper's lifetime
    #[doc(alias = "SDL_Sensor")]
    pub unsafe fn from_raw(raw: *mut SDL_Sensor, subsystem: SensorSubsystem) -> Self {
        debug_assert!(!raw.is_null(), "from_raw called with null pointer");
        Self { subsystem, raw }
    }

    #[inline]
    pub const fn subsystem(&self) -> &SensorSubsystem {
        &self.subsystem
    }

    /// Return the name of the sensor or an empty string if no name
    /// is found.
    #[doc(alias = "SDL_GetSensorName")]
    pub fn name(&self) -> String {
        let name = unsafe { sys::sensor::SDL_GetSensorName(self.raw) };

        c_str_to_string(name)
    }

    #[doc(alias = "SDL_GetSensorID")]
    pub fn instance_id(&self) -> u32 {
        let result = unsafe { sys::sensor::SDL_GetSensorID(self.raw) };

        if result == sys::sensor::SDL_SensorID(0) {
            // Should only fail if the joystick is NULL.
            panic!("{}", get_error())
        } else {
            result.0
        }
    }

    /// Return the type of the sensor or `Unknown` if unsupported.
    #[doc(alias = "SDL_GetSensorType")]
    pub fn sensor_type(&self) -> SensorType {
        let result = unsafe { sys::sensor::SDL_GetSensorType(self.raw) };

        match result {
            SDL_SensorType::INVALID => {
                panic!("{}", get_error())
            }
            SDL_SensorType::UNKNOWN => SensorType::Unknown,
            SDL_SensorType::ACCEL => SensorType::Accelerometer,
            SDL_SensorType::GYRO => SensorType::Gyroscope,
            SDL_SensorType::ACCEL_L => SensorType::AccelerometerLeft,
            SDL_SensorType::ACCEL_R => SensorType::AccelerometerRight,
            SDL_SensorType::GYRO_L => SensorType::GyroscopeLeft,
            SDL_SensorType::GYRO_R => SensorType::GyroscopeRight,
            _ => SensorType::Unknown,
        }
    }

    /// Get the current data from the sensor.
    ///
    /// Output depends on the type of the sensor. See module documentation for units and axis.
    #[doc(alias = "SDL_GetSensorData")]
    pub fn get_data(&self) -> Result<SensorData, IntegerOrSdlError> {
        let mut data = [0f32; 16];
        let result = unsafe { SDL_GetSensorData(self.raw, data.as_mut_ptr(), data.len() as i32) };

        if !result {
            Err(IntegerOrSdlError::SdlError(get_error()))
        } else {
            Ok(SensorData::new(self.sensor_type(), data))
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum SensorData {
    Gyro([f32; 3]),
    Accel([f32; 3]),
    Unknown([f32; 16]),
}

impl SensorData {
    fn new(sensor_type: SensorType, data: [f32; 16]) -> Self {
        let [x, y, z, ..] = data;
        match sensor_type {
            SensorType::Gyroscope | SensorType::GyroscopeLeft | SensorType::GyroscopeRight => {
                SensorData::Gyro([x, y, z])
            }
            SensorType::Accelerometer
            | SensorType::AccelerometerLeft
            | SensorType::AccelerometerRight => SensorData::Accel([x, y, z]),
            SensorType::Unknown => SensorData::Unknown(data),
        }
    }
}

impl Drop for Sensor {
    #[doc(alias = "SDL_CloseSensor")]
    fn drop(&mut self) {
        unsafe { sys::sensor::SDL_CloseSensor(self.raw) }
    }
}

/// Convert C string `c_str` to a String. Return an empty string if
/// `c_str` is NULL.
fn c_str_to_string(c_str: *const c_char) -> String {
    if c_str.is_null() {
        String::new()
    } else {
        unsafe {
            CStr::from_ptr(c_str as *const _)
                .to_str()
                .unwrap()
                .to_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_matches_sensor_type() {
        let mut data = [0.0; 16];
        data[..3].copy_from_slice(&[1.0, 2.0, 3.0]);

        for gyro in [
            SensorType::Gyroscope,
            SensorType::GyroscopeLeft,
            SensorType::GyroscopeRight,
        ] {
            assert!(matches!(
                SensorData::new(gyro, data),
                SensorData::Gyro([1.0, 2.0, 3.0])
            ));
        }

        for accel in [
            SensorType::Accelerometer,
            SensorType::AccelerometerLeft,
            SensorType::AccelerometerRight,
        ] {
            assert!(matches!(
                SensorData::new(accel, data),
                SensorData::Accel([1.0, 2.0, 3.0])
            ));
        }
    }
}
