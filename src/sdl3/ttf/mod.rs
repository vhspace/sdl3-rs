//! Bindings for the `SDL3_ttf` extension library: fonts and text rendering.
//!
//! This module needs the `ttf` feature:
//!
//! ```sh
//! cargo add sdl3 --features ttf
//! ```

mod context;
mod engine;
mod font;

pub use sdl3_ttf_sys::ttf as sys;

pub use self::context::{get_linked_version, has_been_initialized, init, Sdl3TtfContext};
pub use self::engine::{Text, TextEngine};
pub use self::font::{
    Font, FontError, FontResult, FontStyle, GlyphMetrics, Hinting, PartialRendering,
};
