# sdl3

[![Crates.io Version](https://img.shields.io/crates/v/sdl3)](https://crates.io/crates/sdl3)
[![docs.rs](https://img.shields.io/docsrs/sdl3)](https://docs.rs/sdl3)
[![Checks](https://github.com/vhspace/sdl3-rs/actions/workflows/checks.yml/badge.svg?branch=master)](https://github.com/vhspace/sdl3-rs/actions/workflows/checks.yml)
[![Discord](https://dcbadge.limes.pink/api/server/https://discord.gg/RE93FmF6Um?style=flat)](https://discord.gg/qMyEpKVnCD)

Safe Rust bindings for [SDL3](https://www.libsdl.org/).

SDL (Simple DirectMedia Layer) is a cross-platform library that handles windows, input, audio,
2D rendering, GPU access and more. This crate wraps the low-level
[sdl3-sys](https://crates.io/crates/sdl3-sys) bindings so you don't have to manage SDL's memory
or raw pointers yourself. The raw bindings are re-exported as `sdl3::sys` for anything that
isn't wrapped yet.

[API docs](https://docs.rs/sdl3) |
[Examples](https://github.com/vhspace/sdl3-rs/tree/master/examples) |
[Changelog](https://github.com/vhspace/sdl3-rs/blob/master/CHANGELOG.md) |
[Road to 1.0](https://github.com/vhspace/sdl3-rs/issues/576)

## Quick start

```sh
cargo add sdl3 --features build-from-source
```

`build-from-source` compiles SDL3 as part of your build, so SDL doesn't have to be installed.
It needs CMake and a C compiler, and on Linux the
[packages SDL builds against](https://github.com/libsdl-org/SDL/blob/main/docs/README-linux.md#build-dependencies).
To use an SDL3 you already have, leave the feature out and see [Linking SDL3](#linking-sdl3).

```rust,no_run
use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::pixels::Color;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sdl_context = sdl3::init()?;
    let video = sdl_context.video()?;
    let window = video.window("sdl3 demo", 800, 600).position_centered().build()?;
    let mut canvas = window.into_canvas();
    let mut event_pump = sdl_context.event_pump()?;

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown { keycode: Some(Keycode::Escape), .. } => break 'running,
                _ => {}
            }
        }

        canvas.set_draw_color(Color::RGB(0, 64, 255));
        canvas.clear();
        canvas.present();

        std::thread::sleep(Duration::from_millis(16));
    }
    Ok(())
}
```

This opens a blue window that closes on Escape. The
[API documentation](https://docs.rs/sdl3) covers each module, and `cargo doc --open` builds
the same docs locally.

The minimum supported Rust version is 1.85. The examples and tests may need a newer one.

## Linking SDL3

With none of the features below, the build uses an SDL3 that is already installed. It asks
pkg-config, then vcpkg, and otherwise leaves it to the linker's default search path. The
installed SDL has to be 3.4.0 or newer, because the crate calls functions added in 3.4.

| Feature | What it does |
| --- | --- |
| `build-from-source` | Build SDL3 (and any enabled extension libraries) from source and link dynamically |
| `build-from-source-static` | Build from source and link statically, so there's no SDL shared library to ship |
| `build-from-source-unix-console` | Same as `build-from-source`, but lets SDL3 build without X11 or Wayland on Unix. No difference on other platforms. Add `build-from-source-static` for a static build |
| `static-link` | Link an installed SDL3 statically |
| `link-framework` | Link `SDL3.xcframework` on Apple platforms. It has to be in `/Library/Frameworks` or `~/Library/Frameworks` |
| `use-pkg-config`, `use-vcpkg` | Look for SDL3 with pkg-config or vcpkg. Both are already on by default through sdl3-sys |

These map to [sdl3-sys features](https://codeberg.org/maia/sdl3-sys-rs/src/branch/main/sdl3-sys#usage),
which go into more detail.

Things to know:

- With `build-from-source`, the SDL3 shared library is built into Cargo's target directory.
  `cargo run` and `cargo test` find it there, but a binary you hand to someone else needs the
  library shipped with it, somewhere the system's loader looks. The same goes for the extension
  libraries. `build-from-source-static` avoids this.
- Without a `build-from-source` feature, the `image`, `ttf`, `mixer` and `net` features need
  their own libraries (SDL3_image and so on) installed as well.
- `build-from-source-static` doesn't build SDL_net yet. Use `net` with `build-from-source`, or
  with an installed SDL3_net.
- On Windows, CI doesn't build `ttf` with `build-from-source-static`: harfbuzz ran into C
  runtime linking problems there when the Windows jobs were added. Treat that combination as
  untested.
- On Windows, if the SDL build stops with `couldn't determine visual studio generator`, run it
  from a Visual Studio developer prompt with `CMAKE_GENERATOR=Ninja` set. This project's CI does
  the same.

## Optional features

| Feature | What it enables |
| --- | --- |
| `image` | [SDL_image](https://github.com/libsdl-org/SDL_image) bindings (`sdl3::image`) |
| `ttf` | [SDL_ttf](https://github.com/libsdl-org/SDL_ttf) bindings (`sdl3::ttf`) |
| `mixer` | [SDL_mixer](https://github.com/libsdl-org/SDL_mixer) bindings (`sdl3::mixer`) |
| `net` | [SDL_net](https://github.com/libsdl-org/SDL_net) bindings (`sdl3::net`) |
| `main` | Lets [sdl3-main](https://crates.io/crates/sdl3-main) callbacks take this crate's `Event`, for SDL's main callbacks API |
| `raw-window-handle` | [raw-window-handle](https://crates.io/crates/raw-window-handle) traits for `Window`, for use with wgpu and similar crates |
| `ash` | Use [ash](https://crates.io/crates/ash)'s Vulkan types (`VkInstance`, `VkSurfaceKHR`) in the Vulkan functions |
| `hidapi` | The sensor API (`sdl3::sensor`), the gamepad sensor methods and the gamepad sensor event |
| `unsafe_textures` | Removes the lifetime from `Texture`. Textures are then freed with their renderer, or by the unsafe `Texture::destroy` |
| `debug-impls` | `Debug` for `Guid`, `Joystick` and `Gamepad` |
| `test-mode` | Skips the main thread checks, so tests can initialise SDL from another thread |

## Examples

The [examples](https://github.com/vhspace/sdl3-rs/tree/master/examples) directory has programs
for rendering, the GPU API, audio, input, dialogs, filesystem access and more. Its
[README](https://github.com/vhspace/sdl3-rs/blob/master/examples/README.md) lists them all with
the features and arguments each one needs. Run one from a checkout of this repository:

```sh
cargo run --example demo --features build-from-source
cargo run --example ttf-demo --features build-from-source,ttf -- /path/to/font.ttf
```

| | | |
| :---: | :---: | :---: |
| <img width="260" alt="gpu-texture example: a textured cube drawn with the GPU API" src="https://raw.githubusercontent.com/vhspace/sdl3-rs/master/assets/screenshots/gpu-texture.png"><br>`gpu-texture` | <img width="260" alt="gpu-triangle example: a shaded triangle drawn with the GPU API" src="https://raw.githubusercontent.com/vhspace/sdl3-rs/master/assets/screenshots/gpu-triangle.png"><br>`gpu-triangle` | <img width="260" alt="game-of-life example: a symmetric Game of Life pattern" src="https://raw.githubusercontent.com/vhspace/sdl3-rs/master/assets/screenshots/game-of-life.png"><br>`game-of-life` |
| <img width="260" alt="animation example: three animated sprites" src="https://raw.githubusercontent.com/vhspace/sdl3-rs/master/assets/screenshots/animation.png"><br>`animation` | <img width="260" alt="ttf-demo example: the text Hello Rust!" src="https://raw.githubusercontent.com/vhspace/sdl3-rs/master/assets/screenshots/ttf-demo.png"><br>`ttf-demo` | <img width="260" alt="image-demo example: a photo loaded with SDL_image" src="https://raw.githubusercontent.com/vhspace/sdl3-rs/master/assets/screenshots/image-demo.jpg"><br>`image-demo` |

## What's wrapped

A rough map of SDL 3.4 against this crate as of 0.24, worked out from which SDL functions the
crate calls. "Wrapped" means all or nearly all of the API is covered, and the notes name the
main gaps. "Partial" means the common paths are there and larger parts are missing. SDL's own
[API by category](https://wiki.libsdl.org/SDL3/APIByCategory) page lists everything SDL has.

| SDL API | Module | Status | Notes |
| --- | --- | --- | --- |
| Init, errors, version, platform | `sdl3`, `version` | Wrapped | No `SDL_RunOnMainThread` or `SDL_WasInit` |
| Hints | `hint` | Partial | Get and set by name. No hint callbacks or reset |
| Properties | `properties` | Wrapped | |
| Logging | `log` | Wrapped | |
| Main callbacks | `main` feature | Wrapped | Through [sdl3-main](https://crates.io/crates/sdl3-main) |
| Windows and displays | `video` | Wrapped | Some window functions are missing, among them the setters for parent, modal, always on top, resizable, focusable and aspect ratio on an existing window |
| OpenGL, Vulkan, Metal | `video` | Wrapped | No EGL helpers |
| 2D rendering | `render` | Partial | No vsync control, tiled or 9-grid texture drawing, custom blend modes or GPU render states |
| Surfaces | `surface` | Partial | No flip or rotate, colorspaces, or reading and writing single pixels |
| Pixel formats | `pixels` | Partial | No colorspace API |
| Rectangles | `rect`, `render` | Partial | `Rect` and `Point` are complete. `FRect` and `FPoint` only hold coordinates |
| GPU | `gpu` | Partial | No downloads, mipmap generation, indirect draws or debug labels |
| Audio | `audio` | Partial | Devices, streams, callbacks and WAV loading. No stream channel maps, frequency ratio or postmix callback |
| Events | `event` | Partial | Most event types are decoded. Some arrive as `Event::Unknown`, such as keyboard and mouse hotplug, theme and locale changes, camera events and window display scale changes. No event filters |
| Keyboard | `keyboard` | Wrapped | No listing of separate keyboards |
| Mouse | `mouse` | Partial | No global mouse state, multiple mice or animated cursors |
| Touch | `touch` | Partial | Events, the device list and finger counts. No finger state, device name or type |
| Pen | `event`, `pen` | Wrapped | Pen input arrives as events. No device type query |
| Joystick | `joystick` | Partial | No vendor, product, serial or player index queries |
| Gamepad | `gamepad` | Wrapped | No touchpad finger state or binding queries |
| Sensors | `sensor` (`hidapi` feature) | Partial | Listing, opening and reading sensors. No sensor update event |
| Haptic | `haptic` | Partial | Simple rumble only |
| Clipboard | `clipboard` | Partial | Text only |
| File dialogs | `dialog` | Wrapped | |
| Message boxes | `messagebox` | Wrapped | |
| Filesystem | `filesystem` | Wrapped | |
| I/O streams | `iostream` | Partial | Files and memory, with `std::io` traits. No custom streams |
| Timers | `timer` | Partial | Ticks, delays and timers in milliseconds, and the performance counter. No nanosecond variants |
| CPU info | `cpuinfo` | Wrapped | |
| Opening URLs | `url` | Wrapped | |
| Camera | | Not wrapped | Only the subsystem can be initialised |
| Storage, async I/O | | Not wrapped | |
| Date and time, power, locale | | Not wrapped | |
| System tray, processes, raw HID | | Not wrapped | |
| Threads, mutexes, atomics | | Not wrapped | Use `std` |
| Platform-specific functions (`SDL_system.h`) | | Not wrapped | |
| SDL_image | `image` | Partial | Loading surfaces and textures, saving PNG. No animations |
| SDL_ttf | `ttf` | Partial | Fonts, rendering to surfaces, the renderer text engine. No GPU or surface text engines |
| SDL_mixer | `mixer` | Wrapped | No standalone decoders (`MIX_AudioDecoder`), and no post-mix or track callbacks |
| SDL_net | `net` | Wrapped | |

SDL_sound and SDL_shadercross aren't supported. What is missing from SDL itself can still be
called through `sdl3::sys`. The `ttf`, `mixer` and `net` modules re-export their raw bindings
too, as `sdl3::ttf::sys` and so on. `image` doesn't. Requests and pull requests for wrappers are
welcome.

## Status

The crate is pre-1.0, so a minor version bump can include breaking changes. Each release is
listed in the [changelog](https://github.com/vhspace/sdl3-rs/blob/master/CHANGELOG.md). CI
builds on Linux, macOS and Windows and runs the tests on Linux.

What has to happen before the API can be called stable is tracked in
[Road to 1.0](https://github.com/vhspace/sdl3-rs/issues/576). Comments there are welcome,
especially if you depend on something it proposes to change.

## Contributing

Bug reports, missing bindings, docs fixes and examples are all welcome. Open an
[issue](https://github.com/vhspace/sdl3-rs/issues) or a pull request.
[CONTRIBUTING.md](https://github.com/vhspace/sdl3-rs/blob/master/CONTRIBUTING.md) has the
details. In short:

- Build and test with `--features build-from-source`, so everyone runs the same SDL.
- Before pushing, run `cargo fmt`, `cargo clippy --all-targets` and `cargo test` with that
  feature. CI treats clippy warnings as errors.
- PR titles follow [Conventional Commits](https://www.conventionalcommits.org/), such as
  `fix(render): ...` or `feat(gpu): ...`. The changelog is generated from them.
- The library has to keep building on Rust 1.85.

For questions and discussion, join the #rust channel on [Discord](https://discord.gg/qMyEpKVnCD).

## History

This project was forked from [rust-sdl2](https://github.com/Rust-sdl2/rust-sdl2) and ported to
SDL3 following the [SDL2 to SDL3 migration guide](https://github.com/libsdl-org/SDL/blob/main/docs/README-migration.md).
If you need SDL2, use [rust-sdl2](https://github.com/Rust-sdl2/rust-sdl2).

## License

MIT. See [LICENSE](https://github.com/vhspace/sdl3-rs/blob/master/LICENSE).
