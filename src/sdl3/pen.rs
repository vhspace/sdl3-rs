//! Pen axes, input state and device type. Pen input itself arrives as [`Event`](crate::event::Event) variants.

#[non_exhaustive]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
#[repr(i32)]
pub enum PenAxis {
    Unknown = -1,
    /// Pen pressure.  Unidirectional: 0 to 1.0
    Pressure = sys::pen::SDL_PEN_AXIS_PRESSURE.0,
    /// Pen horizontal tilt angle.  Bidirectional: -90.0 to 90.0 (left-to-right).
    XTilt = sys::pen::SDL_PEN_AXIS_XTILT.0,
    /// Pen vertical tilt angle.  Bidirectional: -90.0 to 90.0 (top-to-down).
    YTilt = sys::pen::SDL_PEN_AXIS_YTILT.0,
    /// Pen distance to drawing surface.  Unidirectional: 0.0 to 1.0
    Distance = sys::pen::SDL_PEN_AXIS_DISTANCE.0,
    /// Pen barrel rotation.  Bidirectional: -180 to 179.9 (clockwise, 0 is facing up, -180.0 is facing down).
    Rotation = sys::pen::SDL_PEN_AXIS_ROTATION.0,
    /// Pen finger wheel or slider (e.g., Airbrush Pen).  Unidirectional: 0 to 1.0
    Slider = sys::pen::SDL_PEN_AXIS_SLIDER.0,
    /// Pressure from squeezing the pen ("barrel pressure").
    TangentialPressure = sys::pen::SDL_PEN_AXIS_TANGENTIAL_PRESSURE.0,
    /// Total known pen axis types in this version of SDL. This number may grow in future releases!
    Count = sys::pen::SDL_PEN_AXIS_COUNT.0,
}

impl PenAxis {
    #[inline]
    pub fn from_ll(axis: sys::pen::SDL_PenAxis) -> PenAxis {
        match axis {
            sys::pen::SDL_PEN_AXIS_PRESSURE => PenAxis::Pressure,
            sys::pen::SDL_PEN_AXIS_XTILT => PenAxis::XTilt,
            sys::pen::SDL_PEN_AXIS_YTILT => PenAxis::YTilt,
            sys::pen::SDL_PEN_AXIS_DISTANCE => PenAxis::Distance,
            sys::pen::SDL_PEN_AXIS_ROTATION => PenAxis::Rotation,
            sys::pen::SDL_PEN_AXIS_SLIDER => PenAxis::Slider,
            sys::pen::SDL_PEN_AXIS_TANGENTIAL_PRESSURE => PenAxis::TangentialPressure,
            sys::pen::SDL_PEN_AXIS_COUNT => PenAxis::Count,
            _ => PenAxis::Unknown,
        }
    }
}

bitflags! {
    /// What a pen was doing when an event was sent.
    #[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
    pub struct PenInputFlags: u32 {
        /// The pen is pressed down.
        const DOWN = sys::pen::SDL_PEN_INPUT_DOWN.0;
        /// Button 1 is pressed.
        const BUTTON_1 = sys::pen::SDL_PEN_INPUT_BUTTON_1.0;
        /// Button 2 is pressed.
        const BUTTON_2 = sys::pen::SDL_PEN_INPUT_BUTTON_2.0;
        /// Button 3 is pressed.
        const BUTTON_3 = sys::pen::SDL_PEN_INPUT_BUTTON_3.0;
        /// Button 4 is pressed.
        const BUTTON_4 = sys::pen::SDL_PEN_INPUT_BUTTON_4.0;
        /// Button 5 is pressed.
        const BUTTON_5 = sys::pen::SDL_PEN_INPUT_BUTTON_5.0;
        /// The eraser tip is in use.
        const ERASER_TIP = sys::pen::SDL_PEN_INPUT_ERASER_TIP.0;
        /// The pen is in proximity.
        const IN_PROXIMITY = sys::pen::SDL_PEN_INPUT_IN_PROXIMITY.0;
    }
}

impl PenInputFlags {
    /// Keeps flags this crate doesn't know about.
    #[inline]
    pub fn from_ll(flags: sys::pen::SDL_PenInputFlags) -> PenInputFlags {
        PenInputFlags::from_bits_retain(flags.0)
    }
}

/// Whether a pen touches the display or a separate surface.
#[non_exhaustive]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum PenDeviceType {
    /// Not known. Some platforms never report it.
    Unknown,
    /// The pen touches the display.
    Direct,
    /// The pen touches something other than the display, such as a graphics tablet.
    Indirect,
}

impl PenDeviceType {
    #[inline]
    pub fn from_ll(device_type: sys::pen::SDL_PenDeviceType) -> PenDeviceType {
        match device_type {
            sys::pen::SDL_PEN_DEVICE_TYPE_DIRECT => PenDeviceType::Direct,
            sys::pen::SDL_PEN_DEVICE_TYPE_INDIRECT => PenDeviceType::Indirect,
            _ => PenDeviceType::Unknown,
        }
    }
}
