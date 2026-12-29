# Examples

Run an example from the repository root with:

```sh
cargo run --example <name> --features build-from-source
```

`build-from-source` builds SDL3 for you. Leave it out to link an installed SDL3 instead (see
[Linking SDL3](../README.md#linking-sdl3)). Examples that need more features or arguments say so
in the "Needs" column. Features are comma separated and arguments go after `--`:

```sh
cargo run --example ttf-demo --features build-from-source,ttf -- /path/to/font.ttf
```

Examples that load files from `assets/` use paths relative to the repository root, so run them
from there. Windowed examples run until the window is closed, and most also quit on Escape.

## Start here

| Example | What it shows | Needs |
| --- | --- | --- |
| `demo` | The smallest useful program: a window, an event loop and a cleared canvas | |
| `events` | Prints every event SDL delivers, apart from mouse motion | |
| `window-properties` | Reads the window position and size each frame and shows them in the title | |
| `main-callbacks-api` | SDL's main callbacks API through [sdl3-main](https://crates.io/crates/sdl3-main), instead of your own loop | `main` |

## 2D rendering

| Example | What it shows | Needs |
| --- | --- | --- |
| `draw_triangle` | Fills a triangle point by point | |
| `spinning_cube` | A wireframe cube drawn with lines | |
| `render-geometry` | Triangles and quads with per-vertex colour through `render_geometry` | |
| `animation` | Sprite sheet animation with `copy_ex` | |
| `renderer-texture` | Writing pixels into a streaming texture | |
| `renderer-yuv` | A YUV streaming texture | |
| `renderer-target` | Rendering into a texture, then drawing that texture | |
| `game-of-life` | Conway's Game of Life on render-target textures. Space pauses, click toggles a cell | |
| `game-of-life-unsafe-textures` | The same, with textures that have no lifetime | `unsafe_textures` |
| `no-renderer` | Drawing straight to the window surface, without a renderer | |

The [renderer](renderer) directory has ports of SDL's own
[renderer examples](https://github.com/libsdl-org/SDL/tree/main/examples/renderer):

| Example | What it shows | Needs |
| --- | --- | --- |
| `renderer_01_change_the_color` | Clearing the window with a changing colour | |
| `renderer_02_primitives` | Points, rectangles and lines | |
| `renderer_03_lines` | Single lines and connected lines | |
| `renderer_04_points` | Many moving points in one draw call | |
| `renderer_05_rectangles` | Outlined and filled rectangles | |
| `renderer_06_textures_lifetime_solution` | Keeping a texture in a struct | `unsafe_textures` |
| `renderer_07_streaming_textures` | Updating a texture every frame | `unsafe_textures` |
| `renderer_08_rotating_textures` | Rotating a texture | `unsafe_textures` |
| `renderer_09_scaling_textures` | Scaling a texture | `unsafe_textures` |

## GPU

These use SDL's GPU API. They ask SDL for a device that takes SPIR-V shaders, and the shaders
they load are SPIR-V files compiled into the example. Only SDL's Vulkan backend takes SPIR-V,
so they need a Vulkan driver. `gpu-triangle`, `gpu-cube` and `gpu-texture` also let SDL pick
Direct3D 12 or Metal, which it tries before Vulkan and which can't load these shaders. Where
that happens, set the environment variable `SDL_GPU_DRIVER=vulkan` to make SDL use Vulkan.

The GLSL sources are in [shaders](shaders). `shaders/compile.sh` rebuilds the `.spv` files with
`glslc` and has to be run from that directory.

| Example | What it shows | Needs |
| --- | --- | --- |
| `gpu-clear` | Creating a GPU device and clearing the swapchain | |
| `gpu-triangle` | A graphics pipeline and one triangle | |
| `gpu-cube` | Vertex and index buffers, a depth buffer and uniforms | |
| `gpu-texture` | Uploading a texture and sampling it | |
| `gpu-particles` | A compute pipeline updating particles | |

To use another graphics library with an SDL window instead:

| Example | What it shows | Needs |
| --- | --- | --- |
| `wgpu-with-raw-window-handle` | Drawing with [wgpu](https://crates.io/crates/wgpu) on a surface made from an SDL window | `raw-window-handle` |

## Audio

| Example | What it shows | Needs |
| --- | --- | --- |
| `audio-squarewave` | Generating sound in an audio callback | |
| `audio-whitenoise` | Changing callback state while it plays | |
| `audio-queue-squarewave` | Queueing samples on a stream instead of using a callback | |
| `audio-wav` | Loading and playing a WAV file | Optional argument: a WAV file. Defaults to `assets/sine.wav` |
| `audio-capture-and-replay` | Recording three seconds from the microphone and playing them back | A recording device |
| `mixer-demo` | SDL_mixer: music on one track, a sound effect on another, gain and fade out | `mixer`. Arguments: a music file, optionally a sound effect file |

## Input

| Example | What it shows | Needs |
| --- | --- | --- |
| `keyboard-state` | Polling which keys are down | |
| `mouse-state` | Polling mouse position and buttons | |
| `relative-mouse-state` | Relative mouse motion while the left button is held | |
| `cursor` | A custom mouse cursor loaded from an image | `image`. Argument: an image file, for example `assets/cursor.png` |
| `joystick` | Joystick axes, buttons, hats and rumble | A joystick |
| `gamepad` | Gamepad buttons, axes, touchpad and rumble | A gamepad |
| `sensors` | Gamepad accelerometer and gyroscope readings | `hidapi`. A gamepad with motion sensors |
| `haptic` | Rumble through the haptic API | A joystick with force feedback |
| `virtual-joysticks` | Creating a virtual joystick and setting its state | |

## Dialogs and system

| Example | What it shows | Needs |
| --- | --- | --- |
| `message-box` | Simple and custom message boxes | |
| `dialog` | Native file dialogs. O opens files, D picks a folder, S saves | |
| `filesystem` | Base and user paths, directory listing, globbing, creating and removing directories | |
| `properties` | SDL property groups | |
| `log` | SDL's logging functions and priorities | |

## Extension libraries

| Example | What it shows | Needs |
| --- | --- | --- |
| `image-demo` | Loading an image into a texture with SDL_image | `image`. Argument: an image file |
| `ttf-demo` | Rendering text with SDL_ttf | `ttf`. Arguments: a font file, optionally a fallback font |
| `resource-manager` | Caching textures and fonts | `image`, `ttf`. Arguments: an image file and a font file |
| `net-echo` | A TCP echo server and client on localhost with SDL_net | `net` |

`mixer-demo` and `cursor` are listed under Audio and Input.

## Demo games

| Example | What it shows | Needs |
| --- | --- | --- |
| `demo_games_02_woodeneye` | A port of SDL's [woodeneye-008](https://github.com/libsdl-org/SDL/tree/main/examples/demo/02-woodeneye-008) demo, a split-screen shooter | |
