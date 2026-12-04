//!
//! Bindings for the `SDL3_ttf` extension library.
//!
//!
//! Note that you need to build with the
//! feature `ttf` for this module to be enabled,
//! like so:
//!
//! ```bash
//! $ cargo build --features "ttf"
//! ```
//!
//! If you want to use this with from inside your own
//! crate, you will need to add this in your Cargo.toml
//!
//! ```toml
//! [dependencies.sdl3]
//! version = ...
//! default-features = false
//! features = ["ttf"]
//! ```

//! \* GLTextEngine is currently unsupported
pub mod engine;
mod scripts;
pub mod text;
pub mod context;
pub mod font;

const NULL_STRING: *const std::ffi::c_char = &raw const *&0;

struct Destructured {
    ptr: *const std::ffi::c_char,
    len: usize,
}

// SDL TTF treats a string of zero length as a null terminated string. This allows empty rust strings to be used by simply replacing them with a string consisting only of a null-terminator, thus satisfying the null-terminated requirement.
trait StrDestructure {
    fn destructure(&self) -> Destructured;
}
impl StrDestructure for &str {
    fn destructure(&self) -> Destructured {
        match self.len() {
            0 => Destructured {
                ptr: NULL_STRING,
                len: 0,
            },
            len => Destructured {
                ptr: self.as_bytes().as_ptr().cast(),
                len,
            },
        }
    }
}

pub use self::engine::{OwnedTextEngine, TextEngine};
pub use self::text::{OwnedText, Text};
pub use sdl3_ttf_sys::ttf as sys;


pub use self::context::{get_linked_version, has_been_initialized, init, Sdl3TtfContext};
pub use self::font::{
    Font, FontError, FontResult, FontStyle, GlyphMetrics, Hinting, PartialRendering,
};

