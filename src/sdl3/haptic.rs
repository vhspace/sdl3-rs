//! Force feedback (haptics). Only simple rumble is wrapped at the moment.

use crate::sys;
use sys::joystick::{SDL_CloseJoystick, SDL_OpenJoystick};

use crate::common::IntegerOrSdlError;
use crate::get_error;
use crate::HapticSubsystem;

impl HapticSubsystem {
    /// Attempt to open the joystick at index `joystick_index` and return its haptic device.
    #[doc(alias = "SDL_OpenJoystick")]
    pub fn open_from_joystick_id(&self, joystick_index: u32) -> Result<Haptic, IntegerOrSdlError> {
        use crate::common::IntegerOrSdlError::*;

        let joystick = unsafe { SDL_OpenJoystick(sys::joystick::SDL_JoystickID(joystick_index)) };
        let haptic = unsafe { sys::haptic::SDL_OpenHapticFromJoystick(joystick) };

        if haptic.is_null() {
            let error = get_error();
            unsafe { SDL_CloseJoystick(joystick) };
            Err(SdlError(error))
        } else {
            unsafe { sys::haptic::SDL_InitHapticRumble(haptic) };
            Ok(Haptic {
                subsystem: self.clone(),
                raw: haptic,
                joystick,
            })
        }
    }
}

/// Wrapper around the `SDL_Haptic` object
pub struct Haptic {
    subsystem: HapticSubsystem,
    raw: *mut sys::haptic::SDL_Haptic,
    joystick: *mut sys::joystick::SDL_Joystick, // opened for this device, closed after it (null if none)
}

impl Haptic {
    /// Returns the raw SDL_Haptic pointer.
    ///
    /// This can be used to call raw SDL functions that aren't wrapped by this crate.
    #[doc(alias = "SDL_Haptic")]
    pub fn raw(&self) -> *mut sys::haptic::SDL_Haptic {
        self.raw
    }

    /// Creates a `Haptic` from a raw SDL_Haptic pointer.
    ///
    /// # Safety
    ///
    /// - `raw` must be a valid, non-null pointer to an `SDL_Haptic`
    /// - The pointer must not be owned by another wrapper (to avoid double-free)
    /// - The caller must ensure the pointer remains valid for the wrapper's lifetime
    #[doc(alias = "SDL_Haptic")]
    pub unsafe fn from_raw(raw: *mut sys::haptic::SDL_Haptic, subsystem: HapticSubsystem) -> Self {
        debug_assert!(!raw.is_null(), "from_raw called with null pointer");
        Self {
            subsystem,
            raw,
            joystick: std::ptr::null_mut(),
        }
    }

    #[inline]
    pub fn subsystem(&self) -> &HapticSubsystem {
        &self.subsystem
    }

    /// Run a simple rumble effect on the haptic device.
    #[doc(alias = "SDL_PlayHapticRumble")]
    pub fn rumble_play(&mut self, strength: f32, duration: u32) {
        unsafe { sys::haptic::SDL_PlayHapticRumble(self.raw, strength, duration) };
    }

    /// Stop the simple rumble on the haptic device.
    #[doc(alias = "SDL_StopHapticRumble")]
    pub fn rumble_stop(&mut self) {
        unsafe { sys::haptic::SDL_StopHapticRumble(self.raw) };
    }
}

impl Drop for Haptic {
    #[doc(alias = "SDL_CloseHaptic")]
    fn drop(&mut self) {
        unsafe {
            sys::haptic::SDL_CloseHaptic(self.raw);
            if !self.joystick.is_null() {
                SDL_CloseJoystick(self.joystick);
            }
        }
    }
}
