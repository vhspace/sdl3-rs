# SDL3 [![Crates.io Version](https://img.shields.io/crates/v/sdl3)](https://crates.io/crates/sdl3) [![docs.rs](https://img.shields.io/docsrs/sdl3)](https://docs.rs/sdl3) [![](https://dcbadge.limes.pink/api/server/https://discord.gg/RE93FmF6Um?style=flat)](https://discord.gg/qMyEpKVnCD)

Safe, idiomatic Rust bindings for [SDL3](https://www.libsdl.org/).

SDL (Simple DirectMedia Layer) is a cross-platform library that handles windows, input, audio,
2D rendering, GPU access, cameras, sensors and much more. It officially supports Windows, macOS,
Linux, iOS and Android, plus several other platforms. See the
[SDL3 API by category](https://wiki.libsdl.org/SDL3/APIByCategory) for everything it covers.

This crate wraps the low-level [sdl3-sys](https://codeberg.org/maia/sdl3-sys-rs) bindings so you
don't have to manage SDL's memory or raw pointers yourself.

## Quick start

```sh
cargo add sdl3 --features build-from-source
```

`build-from-source` compiles SDL3 with your crate, so you don't need SDL installed. See
[Linking SDL3](#linking-sdl3) for the other options.

```rust,no_run
use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::pixels::Color;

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
    }
    Ok(())
}
```

The [API documentation](https://docs.rs/sdl3/latest/sdl3/) covers each module. For offline docs,
run `cargo doc --package sdl3 --open`.

The minimum supported Rust version is 1.85. Running the examples and tests may need a newer one.

## Linking SDL3

With no linking feature enabled, `sdl3` links dynamically against an SDL3 library that's already
installed on the system. Enable one of these to change that:

| Feature | What it does |
| --- | --- |
| `build-from-source` | Build SDL3 (and any enabled extension libraries) from source and link dynamically |
| `build-from-source-static` | Build from source and link statically, so there's no SDL shared library to ship |
| `use-pkg-config` | Find a system SDL3 with pkg-config |
| `use-vcpkg` | Find SDL3 with vcpkg |
| `static-link` | Link a system SDL3 statically |
| `link-framework` | Link `SDL3.framework` on Apple platforms |

These map to [sdl3-sys features](https://codeberg.org/maia/sdl3-sys-rs/src/branch/main/sdl3-sys#usage),
which go into more detail.

## Optional features

| Feature | What it enables |
| --- | --- |
| `image` | [SDL_image](https://github.com/libsdl-org/SDL_image) bindings (`sdl3::image`) |
| `ttf` | [SDL_ttf](https://github.com/libsdl-org/SDL_ttf) bindings (`sdl3::ttf`) |
| `mixer` | [SDL_mixer](https://github.com/libsdl-org/SDL_mixer) bindings (`sdl3::mixer`) |
| `net` | [SDL_net](https://github.com/libsdl-org/SDL_net) bindings (`sdl3::net`). Use it with `build-from-source`, not `build-from-source-static` |
| `main` | Integration with [sdl3-main](https://crates.io/crates/sdl3-main) for SDL's main callbacks |
| `raw-window-handle` | `raw-window-handle` traits for windows, for use with wgpu and similar crates |
| `ash` | Use [ash](https://crates.io/crates/ash)'s Vulkan types (`VkInstance`, `VkSurfaceKHR`) in the Vulkan functions |
| `hidapi` | The sensor API (`sdl3::sensor`) and sensor events |
| `unsafe_textures` | Removes the lifetime from `Texture`, so you're responsible for not using one after its renderer is gone |
| `debug-impls` | `Debug` impls on the sdl3-sys types |

## Examples

The [examples](https://github.com/vhspace/sdl3-rs/tree/master/examples) directory covers
rendering, the GPU API, audio, input, dialogs, filesystem access and more. Run one with:

```sh
cargo run --example demo --features build-from-source
```

Some examples need an extra feature, such as `image` or `ttf`. Cargo will tell you which one.

## Extension libraries

| Library | Status |
| --- | --- |
| SDL_image | ✅ Supported (`image` feature) |
| SDL_mixer | ✅ Supported (`mixer` feature) |
| SDL_ttf | ✅ Supported (`ttf` feature) |
| SDL_net | ✅ Supported (`net` feature) |
| sdl3-main | ✅ Supported (`main` feature) |
| SDL_sound | ❌ Not currently supported |
| SDL_shadercross | ❌ Not currently supported |

## Status

The SDL2 to SDL3 migration is done: every module uses SDL3 and sdl3-sys, and the tests and
examples have been ported. Some
[new SDL3 features](https://wiki.libsdl.org/SDL3/NewFeatures) don't have safe wrappers yet. You
can always reach them through `sdl3::sys` in the meantime.

The crate is still pre-1.0, so minor version bumps can include breaking changes. Each release is
listed in the [changelog](https://github.com/vhspace/sdl3-rs/blob/master/CHANGELOG.md).

## Contributing

Bug reports, missing bindings, docs fixes and examples are all welcome. Open an
[issue](https://github.com/vhspace/sdl3-rs/issues) or a pull request. PR titles follow
[Conventional Commits](https://www.conventionalcommits.org/), such as `fix(render): ...` or
`feat(gpu): ...`.

For questions and discussion, join the #rust channel on [Discord](https://discord.gg/qMyEpKVnCD).

## History

This project was forked from [rust-sdl2](https://github.com/Rust-sdl2/rust-sdl2) and ported to
SDL3 following the [SDL2 to SDL3 migration guide](https://github.com/libsdl-org/SDL/blob/main/docs/README-migration.md).
If you need SDL2, use [rust-sdl2](https://github.com/Rust-sdl2/rust-sdl2).

## Screenshots

<img width="873" alt="Screenshot 2024-10-22 at 1 13 20 PM" src="https://github.com/user-attachments/assets/3f2b7399-b8fd-4dc7-9d09-7fa04eff0e8a">
