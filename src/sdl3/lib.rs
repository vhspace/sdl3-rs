//! Safe Rust bindings for [SDL3](https://www.libsdl.org/), a cross-platform library for
//! windows, input, audio, 2D rendering and GPU access.
//!
//! The raw bindings come from [`sdl3-sys`](https://crates.io/crates/sdl3-sys), which is
//! re-exported as [`sdl3::sys`](https://docs.rs/sdl3-sys). Anything this crate doesn't wrap yet
//! can be called through it.
//!
//! # Getting started
//!
//! ```rust,no_run
//! use sdl3::event::Event;
//! use sdl3::keyboard::Keycode;
//! use sdl3::pixels::Color;
//! use std::time::Duration;
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let sdl_context = sdl3::init()?;
//!     let video_subsystem = sdl_context.video()?;
//!
//!     let window = video_subsystem
//!         .window("sdl3 demo", 800, 600)
//!         .position_centered()
//!         .build()?;
//!     let mut canvas = window.into_canvas();
//!     let mut event_pump = sdl_context.event_pump()?;
//!
//!     let mut i = 0;
//!     'running: loop {
//!         for event in event_pump.poll_iter() {
//!             match event {
//!                 Event::Quit { .. }
//!                 | Event::KeyDown { keycode: Some(Keycode::Escape), .. } => break 'running,
//!                 _ => {}
//!             }
//!         }
//!
//!         i = (i + 1) % 255;
//!         canvas.set_draw_color(Color::RGB(i, 64, 255 - i));
//!         canvas.clear();
//!         // The rest of the frame is drawn here.
//!         canvas.present();
//!
//!         std::thread::sleep(Duration::from_millis(16));
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! The [examples directory](https://github.com/vhspace/sdl3-rs/tree/master/examples) has
//! many more.
//!
//! # Overview
//!
//! [`init`] returns the [`Sdl`] context. Call it from the main thread, which is where SDL
//! expects its video and event calls. While SDL is running, `init` from a different thread
//! returns an error. Subsystems are started from the context with [`Sdl::video`],
//! [`Sdl::audio`], [`Sdl::gamepad`] and so on, and each one stays up until its last handle is
//! dropped. Events are read through the single [`EventPump`] from [`Sdl::event_pump`]. SDL
//! itself quits once the context and every subsystem are gone.
//!
//! Most functions that can fail return a `Result`, usually with [`Error`] holding SDL's error
//! message. Some return SDL's `bool` instead.
//!
//! | Area | Modules |
//! |------|---------|
//! | Windows and displays | [`video`] (also OpenGL, Vulkan and Metal), [`messagebox`], [`dialog`], [`clipboard`] |
//! | Drawing | [`render`] (2D), [`gpu`] (3D and compute), [`surface`], [`pixels`], [`rect`] |
//! | Input | [`event`], [`keyboard`], [`mouse`], [`touch`], [`pen`], [`joystick`], [`gamepad`], [`haptic`] |
//! | Audio | [`audio`] |
//! | Files and I/O | [`filesystem`], [`iostream`] |
//! | Everything else | [`timer`], [`hint`], [`properties`], [`log`], [`cpuinfo`], [`version`], [`url`] |
//!
//! The `sensor`, `image`, `ttf`, `mixer`, `net` and `raw_window_handle` modules sit behind
//! [optional features](#optional-features).
//!
//! # Feature Flags
//!
//! ## Linking to `libsdl3`
//!
//! This crate requires the SDL3 library to link and run.
//!
//! Without any of these features enabled, it links an SDL3 that is already installed, normally as a shared library.
//! The build asks `pkg-config`, then `vcpkg`, and otherwise uses the default library search paths.
//! Both lookups are already on through `sdl3-sys`, so `use-pkg-config` and `use-vcpkg` don't have to be enabled for that.
//!
//! If you don't have `libsdl3` installed on your system and just want it to work, we recommend using `build-from-source`.
//! Also see the different build configurations that `sdl3-sys` provides:  <https://codeberg.org/maia/sdl3-sys-rs/src/branch/main/sdl3-sys#usage>
//!
//! | Name                             | Description                                                    |
//! |----------------------------------|----------------------------------------------------------------|
//! | `build-from-source`              | Fetch and build the library from source                        |
//! | `build-from-source-static`       | Fetch and build the library from source and link it statically |
//! | `build-from-source-unix-console` | Same as `build-from-source`, but lets SDL3 build without X11 or Wayland on Unix. No difference on other platforms |
//! | `use-pkg-config`                 | Use `pkg-config` to find the library                           |
//! | `use-vcpkg`                      | Use `vcpkg` to find the library                                |
//! | `static-link`                    | Link the library statically                                    |
//! | `link-framework`                 | Link the library as a framework on macOS                       |
//!
//! ## Optional Features
//!
//! | Name                | Description                                                            |
//! |---------------------|------------------------------------------------------------------------|
//! | `image`             | [SDL_image] bindings in `sdl3::image`: loading images as surfaces and textures, saving surfaces |
//! | `ttf`               | [SDL_ttf] bindings in `sdl3::ttf`: fonts and text rendering            |
//! | `mixer`             | [SDL_mixer] bindings in `sdl3::mixer`: audio mixing and playback       |
//! | `net`               | [SDL_net] bindings in `sdl3::net`: TCP/UDP networking. `build-from-source-static` doesn't build SDL_net, `build-from-source` does |
//! | `main`              | Lets [`sdl3-main`] callbacks take this crate's [`Event`](event::Event) (SDL's main callbacks API) |
//! | `raw-window-handle` | [`raw-window-handle`] traits for [`Window`](video::Window), for use with [`wgpu`] and similar crates |
//! | `ash`               | Use the Vulkan handle types from the [`ash`] crate in the Vulkan functions |
//! | `hidapi`            | The `sdl3::sensor` module, the gamepad sensor methods and the gamepad sensor event |
//! | `unsafe_textures`   | Removes the lifetime from [`Texture`](render::Texture). Textures are then only freed with their renderer, or with the unsafe `Texture::destroy` |
//! | `debug-impls`       | `Debug` for `Guid`, [`Joystick`](joystick::Joystick) and [`Gamepad`](gamepad::Gamepad) |
//! | `test-mode`         | Skips the main thread checks, so tests can initialise SDL from other threads |
//!
//! [SDL_image]: https://github.com/libsdl-org/SDL_image
//! [SDL_ttf]: https://github.com/libsdl-org/SDL_ttf
//! [SDL_mixer]: https://github.com/libsdl-org/SDL_mixer
//! [SDL_net]: https://github.com/libsdl-org/SDL_net
//! [`ash`]: https://docs.rs/ash
//! [`raw-window-handle`]: https://docs.rs/raw-window-handle
//! [`wgpu`]: https://docs.rs/wgpu/latest/wgpu/
//! [`sdl3-main`]: https://docs.rs/sdl3-main/latest/sdl3_main/

#![crate_name = "sdl3"]
#![crate_type = "lib"]
#![allow(
    clippy::cast_lossless,
    clippy::transmute_ptr_to_ref,
    clippy::missing_transmute_annotations,
    clippy::missing_safety_doc
)]

#[macro_use]
extern crate bitflags;
pub extern crate libc;
pub extern crate sdl3_sys as sys;
// use sdl3_sys as sys;

pub use crate::sdl::*;

pub mod clipboard;
pub mod cpuinfo;
#[macro_use]
mod macros;
pub mod audio;
pub mod dialog;
pub mod event;
pub mod filesystem;
pub mod gamepad;
pub mod gpu;
pub mod haptic;
pub mod hint;
pub mod iostream;
pub mod joystick;
pub mod keyboard;
pub mod log;
pub mod messagebox;
pub mod mouse;
pub mod pen;
pub mod pixels;
pub mod properties;
pub mod rect;
pub mod render;
mod sdl;
#[cfg(feature = "hidapi")]
pub mod sensor;
pub mod surface;
pub mod timer;
pub mod touch;
pub mod url;
pub mod version;
pub mod video;

// modules
#[cfg(feature = "image")]
pub mod image;
#[cfg(feature = "mixer")]
pub mod mixer;
#[cfg(feature = "net")]
pub mod net;
#[cfg(feature = "ttf")]
pub mod ttf;

#[cfg(feature = "main")]
mod sdlmain; // this just implements traits, so it doesn't have to be public

mod common;
// Export return types and such from the common module.
pub use crate::common::IntegerOrSdlError;

pub mod guid;
#[cfg(feature = "raw-window-handle")]
pub mod raw_window_handle;
mod util;

// Makes `cargo test` compile the Rust code blocks in the README.
#[cfg(doctest)]
#[doc = include_str!("../../README.md")]
struct ReadmeDoctests;
