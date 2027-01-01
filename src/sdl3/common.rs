use crate::Error;
use std::error;
use std::fmt;

/// A given integer was so big that its representation as a C integer would be
/// negative.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum IntegerOrSdlError {
    IntegerOverflows(&'static str, u32),
    SdlError(Error),
}
/// Validates and converts the given u32 to a positive C integer.
pub fn validate_int(value: u32, name: &'static str) -> Result<::libc::c_int, IntegerOrSdlError> {
    use self::IntegerOrSdlError::*;
    // Many SDL functions will accept `int` values, even if it doesn't make sense
    // for the values to be negative.
    // In the cases that SDL doesn't check negativity, passing negative values
    // could be unsafe.
    // For example, `SDL_GetJoystickButton` uses the index argument to access an
    // array without checking if it's negative, which could potentially lead to
    // segmentation faults.
    if value >= 1 << 31 {
        Err(IntegerOverflows(name, value))
    } else {
        Ok(value as ::libc::c_int)
    }
}

impl fmt::Display for IntegerOrSdlError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use self::IntegerOrSdlError::*;

        match *self {
            IntegerOverflows(name, value) => write!(f, "Integer '{name}' overflows ({value})"),
            SdlError(ref e) => write!(f, "SDL error: {e}"),
        }
    }
}

impl error::Error for IntegerOrSdlError {
    fn description(&self) -> &str {
        use self::IntegerOrSdlError::*;

        match *self {
            IntegerOverflows(_, _) => "integer overflow",
            SdlError(ref e) => &e.0,
        }
    }
}

/// Defines an enum that mirrors an SDL one, with a conversion to the SDL type. The names of the SDL
/// constants are kept as deprecated aliases, since these types used to be re-exports of SDL's.
macro_rules! sdl_enum {
    (
        $(#[$attr:meta])*
        pub enum $name:ident: $ll:path {
            $(
                $(#[$variant_attr:meta])*
                $variant:ident = $old:ident,
            )+
        }
    ) => {
        $(#[$attr])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name {
            $(
                $(#[$variant_attr])*
                $variant,
            )+
        }

        impl $name {
            $(
                #[doc = concat!("Use [`", stringify!($name), "::", stringify!($variant), "`].")]
                #[deprecated(note = "use the variant instead")]
                pub const $old: Self = Self::$variant;
            )+
        }

        impl From<$name> for $ll {
            fn from(value: $name) -> Self {
                match value {
                    $($name::$variant => <$ll>::$old,)+
                }
            }
        }
    };
}
pub(crate) use sdl_enum;
