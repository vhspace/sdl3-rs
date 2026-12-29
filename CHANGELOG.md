# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### <!-- 1 -->Changed
- Test the minimum Rust version and catch undeclared breaking changes ([#584](https://github.com/vhspace/sdl3-rs/pull/584))
- Fail on clippy warnings ([#582](https://github.com/vhspace/sdl3-rs/pull/582))
- Remove the non-functional gfx module ([#578](https://github.com/vhspace/sdl3-rs/pull/578))

### <!-- 2 -->Fixed
- Don't free custom event payloads twice ([#585](https://github.com/vhspace/sdl3-rs/pull/585))
- Restore the previous target with unsafe_textures ([#587](https://github.com/vhspace/sdl3-rs/pull/587))
- Pass raw device to GDK calls, check window before creating Metal view ([#583](https://github.com/vhspace/sdl3-rs/pull/583))
- Get the resource-manager example building again ([#581](https://github.com/vhspace/sdl3-rs/pull/581))
- Use checked conversions for gamepad enums ([#580](https://github.com/vhspace/sdl3-rs/pull/580))
- Keep closure alive while its callback runs ([#579](https://github.com/vhspace/sdl3-rs/pull/579))
- Don't panic on unknown gamepad inputs or invalid UTF-8 ([#577](https://github.com/vhspace/sdl3-rs/pull/577))

## [0.24.0] - 2026-12-24

### <!-- 0 -->Added
- Add button ordering flags ([#568](https://github.com/vhspace/sdl3-rs/pull/568))
- Add DropPosition event ([#547](https://github.com/vhspace/sdl3-rs/pull/547))
- Make Properties::raw public ([#534](https://github.com/vhspace/sdl3-rs/pull/534))
- Add Display::get_current_display_mode ([#533](https://github.com/vhspace/sdl3-rs/pull/533))
- Add Send/Sync WindowHandles struct for wgpu ([#394](https://github.com/vhspace/sdl3-rs/pull/394))

### <!-- 1 -->Changed
- Release 0.24.0 ([#574](https://github.com/vhspace/sdl3-rs/pull/574))
- Run the PR title lint on pull_request ([#559](https://github.com/vhspace/sdl3-rs/pull/559))
- Drop the changelog checks dispatch ([#531](https://github.com/vhspace/sdl3-rs/pull/531))
- Dispatch checks on the changelog PR ([#529](https://github.com/vhspace/sdl3-rs/pull/529))

### <!-- 2 -->Fixed
- Map SDL_EVENT_RENDER_DEVICE_LOST ([#560](https://github.com/vhspace/sdl3-rs/pull/560))
- Make PathInfo accessors public ([#541](https://github.com/vhspace/sdl3-rs/pull/541))
- Handles that outlive or close what they don't own (gamepad, GL context, GPU command buffer) ([#558](https://github.com/vhspace/sdl3-rs/pull/558))
- Leaks in log, gamepad mapping, touch, haptic and properties ([#554](https://github.com/vhspace/sdl3-rs/pull/554))
- Map the ICC profile, display changed and hit test window events ([#535](https://github.com/vhspace/sdl3-rs/pull/535))

### <!-- 4 -->Dependencies
- Bump softprops/action-gh-release from 3.0.5 to 3.1.0 ([#569](https://github.com/vhspace/sdl3-rs/pull/569))
- Bump peter-evans/create-pull-request from 8.1.3 to 8.1.4 ([#567](https://github.com/vhspace/sdl3-rs/pull/567))
- Bump libc from 0.2.191 to 0.2.192 ([#573](https://github.com/vhspace/sdl3-rs/pull/573))
- Bump sdl3-net-sys from 0.7.0+SDL-net-3.2.0 to 0.7.1+SDL-net-3.2.0 ([#572](https://github.com/vhspace/sdl3-rs/pull/572))
- Bump sdl3-ttf-sys from 0.7.2+SDL-ttf-3.2.2 to 0.7.3+SDL-ttf-3.2.2 ([#571](https://github.com/vhspace/sdl3-rs/pull/571))
- Bump env_logger from 0.11.12 to 0.11.13 ([#561](https://github.com/vhspace/sdl3-rs/pull/561))
- Bump rand from 0.10.4 to 0.10.5 ([#562](https://github.com/vhspace/sdl3-rs/pull/562))
- Bump sdl3-image-sys from 0.7.1+SDL-image-3.4.8 to 0.7.2+SDL-image-3.4.10 ([#563](https://github.com/vhspace/sdl3-rs/pull/563))
- Drop the stale windows-core dev pin ([#540](https://github.com/vhspace/sdl3-rs/pull/540))
- Bump wgpu from 30.0.2 to 31.0.1 ([#545](https://github.com/vhspace/sdl3-rs/pull/545))
- Bump dtolnay/rust-toolchain from 683b588c487a69d01f6c6ddf40f036ff682cc2c8 to d915a31d3cb64096b97269d1c7dd6373c82e7d31 ([#546](https://github.com/vhspace/sdl3-rs/pull/546))
- Bump sdl3-mixer-sys from 0.7.0+SDL-mixer-3.2.4 to 0.7.1+SDL-mixer-3.2.6 ([#544](https://github.com/vhspace/sdl3-rs/pull/544))
- Bump sdl3-ttf-sys from 0.7.1+SDL-ttf-3.2.2 to 0.7.2+SDL-ttf-3.2.2 ([#542](https://github.com/vhspace/sdl3-rs/pull/542))
- Bump sdl3-sys from 0.7.3+SDL-3.4.20 to 0.7.4+SDL-3.4.22 ([#543](https://github.com/vhspace/sdl3-rs/pull/543))
- Bump softprops/action-gh-release from 3.0.4 to 3.0.5 ([#538](https://github.com/vhspace/sdl3-rs/pull/538))
- Bump amannn/action-semantic-pull-request from 6.1.3 to 6.1.4 ([#528](https://github.com/vhspace/sdl3-rs/pull/528))

### <!-- 5 -->Documentation
- Refresh README for crates.io ([#565](https://github.com/vhspace/sdl3-rs/pull/565))

## [0.23.0] - 2026-11-28

### <!-- 0 -->Added
- Remove lifetime from KeyboardState ([#516](https://github.com/vhspace/sdl3-rs/pull/516))
- Expose the window Metal view and layer ([#509](https://github.com/vhspace/sdl3-rs/pull/509))
- Make Font::try_clone public ([#503](https://github.com/vhspace/sdl3-rs/pull/503))

### <!-- 1 -->Changed
- Skip cargo publish when the version is already on crates.io ([#449](https://github.com/vhspace/sdl3-rs/pull/449))

### <!-- 2 -->Fixed
- Take &self in Window::set_title ([#510](https://github.com/vhspace/sdl3-rs/pull/510))
- Make Event::from_ll unsafe ([#526](https://github.com/vhspace/sdl3-rs/pull/526))
- Take Mod in Keycode::from_scancode ([#508](https://github.com/vhspace/sdl3-rs/pull/508))
- Return an owned String from Window::title ([#513](https://github.com/vhspace/sdl3-rs/pull/513))
- Take &Texture in DepthStencilTargetInfo::with_texture ([#519](https://github.com/vhspace/sdl3-rs/pull/519))
- Require the video subsystem to create a device ([#511](https://github.com/vhspace/sdl3-rs/pull/511))
- Remove unneeded unsafe around Version::from_ll ([#502](https://github.com/vhspace/sdl3-rs/pull/502))

### <!-- 4 -->Dependencies
- Bump peter-evans/create-pull-request from 8.1.2 to 8.1.3 ([#512](https://github.com/vhspace/sdl3-rs/pull/512))
- Bump amannn/action-semantic-pull-request from 6.1.2 to 6.1.3 ([#523](https://github.com/vhspace/sdl3-rs/pull/523))
- Bump wgpu from 30.0.1 to 30.0.2 ([#514](https://github.com/vhspace/sdl3-rs/pull/514))
- Bump rand from 0.10.3 to 0.10.4 ([#518](https://github.com/vhspace/sdl3-rs/pull/518))
- Bump env_logger from 0.11.11 to 0.11.12 ([#521](https://github.com/vhspace/sdl3-rs/pull/521))
- Bump pollster from 1.0.1 to 1.0.3 ([#522](https://github.com/vhspace/sdl3-rs/pull/522))
- Bump sdl3-sys from 0.7.2+SDL-3.4.18 to 0.7.3+SDL-3.4.20 ([#507](https://github.com/vhspace/sdl3-rs/pull/507))
- Bump softprops/action-gh-release from 3.0.3 to 3.0.4 ([#506](https://github.com/vhspace/sdl3-rs/pull/506))
- Bump peter-evans/create-pull-request from 8.1.1 to 8.1.2 ([#505](https://github.com/vhspace/sdl3-rs/pull/505))
- Bump amannn/action-semantic-pull-request from 6.1.1 to 6.1.2 ([#504](https://github.com/vhspace/sdl3-rs/pull/504))
- Bump softprops/action-gh-release from 3.0.2 to 3.0.3 ([#453](https://github.com/vhspace/sdl3-rs/pull/453))
- Bump dtolnay/rust-toolchain from 6c977a6ca4077a0ceb28ffbe03f59d46e9ac8772 to 683b588c487a69d01f6c6ddf40f036ff682cc2c8 ([#480](https://github.com/vhspace/sdl3-rs/pull/480))

## [0.22.1] - 2026-11-08

### <!-- 2 -->Fixed
- Copy the keyboard state instead of borrowing SDL's array ([#500](https://github.com/vhspace/sdl3-rs/pull/500))
- Reject render passes with no targets or textureless targets ([#498](https://github.com/vhspace/sdl3-rs/pull/498))
- Fix the build on big-endian targets ([#497](https://github.com/vhspace/sdl3-rs/pull/497))
- Bounds check the destination region in upload_to_gpu_texture ([#495](https://github.com/vhspace/sdl3-rs/pull/495))
- Let the Xlib window id cast infer c_ulong ([#494](https://github.com/vhspace/sdl3-rs/pull/494))
- Panic when reading mouse state off the main thread ([#493](https://github.com/vhspace/sdl3-rs/pull/493))
- Check for NULL from SDL_GetPrefPath and SDL_GetBasePath ([#492](https://github.com/vhspace/sdl3-rs/pull/492))

## [0.22.0] - 2026-11-02

### <!-- 0 -->Added
- Convert between TextureFormat and PixelFormat ([#482](https://github.com/vhspace/sdl3-rs/pull/482))
- Add pinch gesture events and drop the SDL2 gesture leftovers ([#458](https://github.com/vhspace/sdl3-rs/pull/458))
- Add ColorTargetInfo::with_resolve_texture and MultisampleState builder ([#456](https://github.com/vhspace/sdl3-rs/pull/456))
- Take a PropertyName in set_app_metadata_property ([#459](https://github.com/vhspace/sdl3-rs/pull/459))
- Add GLAttr::reset ([#475](https://github.com/vhspace/sdl3-rs/pull/475))
- Add fullscreen events ([#466](https://github.com/vhspace/sdl3-rs/pull/466))
- Support fallback fonts ([#461](https://github.com/vhspace/sdl3-rs/pull/461))
- Made conversions from i/u32 to and from keycodes and scancodes ([#460](https://github.com/vhspace/sdl3-rs/pull/460))

### <!-- 1 -->Changed
- Build SDL3 from source in the publish workflow ([#487](https://github.com/vhspace/sdl3-rs/pull/487))
- Fix deprecation warnings ([#476](https://github.com/vhspace/sdl3-rs/pull/476))

### <!-- 2 -->Fixed
- Tie GPU target and region infos to the textures they borrow ([#490](https://github.com/vhspace/sdl3-rs/pull/490))
- Make the dialog callback Send and stop leaking or dangling its data ([#488](https://github.com/vhspace/sdl3-rs/pull/488))
- Fix sdl3-sys repo url ([#452](https://github.com/vhspace/sdl3-rs/pull/452))

### <!-- 4 -->Dependencies
- Bump orhun/git-cliff-action from 4.9.0 to 4.9.1 ([#467](https://github.com/vhspace/sdl3-rs/pull/467))
- Update chacha20 to 0.10.2 ([#455](https://github.com/vhspace/sdl3-rs/pull/455))
- Bump libc from 0.2.190 to 0.2.191 ([#484](https://github.com/vhspace/sdl3-rs/pull/484))
- Bump windows-core from 0.62.2 to 0.100.0 ([#454](https://github.com/vhspace/sdl3-rs/pull/454))
- Bump bitflags from 2.13.1 to 2.13.2 ([#462](https://github.com/vhspace/sdl3-rs/pull/462))
- Bump rand from 0.10.2 to 0.10.3 ([#468](https://github.com/vhspace/sdl3-rs/pull/468))
- Bump libc from 0.2.189 to 0.2.190 ([#470](https://github.com/vhspace/sdl3-rs/pull/470))
- Bump objc2 from 0.6.4 to 0.6.5 ([#472](https://github.com/vhspace/sdl3-rs/pull/472))
- Bump sdl3-image-sys ([#473](https://github.com/vhspace/sdl3-rs/pull/473))
- Bump sdl3-sys from 0.7.1+SDL-3.4.16 to 0.7.2+SDL-3.4.18 ([#471](https://github.com/vhspace/sdl3-rs/pull/471))
- Bump actions/checkout from 7.0.0 to 7.0.1 ([#425](https://github.com/vhspace/sdl3-rs/pull/425))

### <!-- 5 -->Documentation
- Document the file dialog API ([#457](https://github.com/vhspace/sdl3-rs/pull/457))

## [0.20.0] - 2026-09-07

### <!-- 0 -->Added
- Initial SDL3_net bindings ([#390](https://github.com/vhspace/sdl3-rs/pull/390))
- Add consistent raw pointer access across wrapper types ([#328](https://github.com/vhspace/sdl3-rs/pull/328))
- Accept FnMut closures in enumerate_directory ([#383](https://github.com/vhspace/sdl3-rs/pull/383))
- Add text input properties and get text input area ([#436](https://github.com/vhspace/sdl3-rs/pull/436))

### <!-- 1 -->Changed
- Rename Controller* events to Gamepad* for SDL3 consistency ([#323](https://github.com/vhspace/sdl3-rs/pull/323))

### <!-- 2 -->Fixed
- Use JoystickId for joystick/gamepad event `which` fields ([#322](https://github.com/vhspace/sdl3-rs/pull/322))
- Add `Display` and `Error` impls to `PropertiesError` ([#439](https://github.com/vhspace/sdl3-rs/pull/439))
- Handle null texture case in wait_and_acquire_swapchain_texture ([#444](https://github.com/vhspace/sdl3-rs/pull/444))
- Update render_geometry_raw docs from Color -> FColor ([#447](https://github.com/vhspace/sdl3-rs/pull/447))

### <!-- 4 -->Dependencies
- Bump wgpu to 30 and update the raw-window-handle example ([#434](https://github.com/vhspace/sdl3-rs/pull/434))
- Bump softprops/action-gh-release from 3.0.1 to 3.0.2 ([#421](https://github.com/vhspace/sdl3-rs/pull/421))
- Bump orhun/git-cliff-action from 4.8.0 to 4.9.0 ([#445](https://github.com/vhspace/sdl3-rs/pull/445))

## [0.19.0] - 2026-09-06

### <!-- 0 -->Added
- Add Texture::with_surface ([#442](https://github.com/vhspace/sdl3-rs/pull/442))
- Add FingerCanceled to EventType and Event. ([#438](https://github.com/vhspace/sdl3-rs/pull/438))
- Add `RenderPass::bind_vertex_samplers` ([#440](https://github.com/vhspace/sdl3-rs/pull/440))
- Add window properties, shape, and safe area APIs ([#428](https://github.com/vhspace/sdl3-rs/pull/428))
- Add optional Debug impls ([#424](https://github.com/vhspace/sdl3-rs/pull/424))
- Add safe set_blend_constants method ([#411](https://github.com/vhspace/sdl3-rs/pull/411))
- Support loading/saving PNGs without `image` feature ([#393](https://github.com/vhspace/sdl3-rs/pull/393))
- Return error when enabling/disabling screen saver ([#392](https://github.com/vhspace/sdl3-rs/pull/392))

### <!-- 1 -->Changed
- Update sdl3-sys to 0.7 ([#446](https://github.com/vhspace/sdl3-rs/pull/446))
- Update status of SDL_sound and SDL_net ([#441](https://github.com/vhspace/sdl3-rs/pull/441))
- Implemented set_app_metadata and set_app_metadata_property. ([#418](https://github.com/vhspace/sdl3-rs/pull/418))
- Sync mod state with sdl3 doc ([#417](https://github.com/vhspace/sdl3-rs/pull/417))
- Fix Windows build by forcing Ninja cmake generator ([#407](https://github.com/vhspace/sdl3-rs/pull/407))
- Allow 'net' scope in PR title linter ([#391](https://github.com/vhspace/sdl3-rs/pull/391))
- Fix potential ub in find_glyph_metrics ([#387](https://github.com/vhspace/sdl3-rs/pull/387))

### <!-- 4 -->Dependencies
- Bump env_logger from 0.11.10 to 0.11.11 ([#409](https://github.com/vhspace/sdl3-rs/pull/409))
- Bump sdl3-main from 0.6.3 to 0.6.4 ([#404](https://github.com/vhspace/sdl3-rs/pull/404))
- Bump rand from 0.10.1 to 0.10.2 ([#415](https://github.com/vhspace/sdl3-rs/pull/415))
- Bump pollster from 0.4.0 to 1.0.1 ([#420](https://github.com/vhspace/sdl3-rs/pull/420))
- Bump bitflags from 2.11.1 to 2.13.1 ([#423](https://github.com/vhspace/sdl3-rs/pull/423))
- Bump libc from 0.2.186 to 0.2.189 ([#427](https://github.com/vhspace/sdl3-rs/pull/427))
- Bump sdl3-sys from 0.6.6+SDL-3.4.10 to 0.6.8+SDL-3.4.14 ([#433](https://github.com/vhspace/sdl3-rs/pull/433))
- Bump dtolnay/rust-toolchain ([#432](https://github.com/vhspace/sdl3-rs/pull/432))
- Bump softprops/action-gh-release from 3.0.0 to 3.0.1 ([#406](https://github.com/vhspace/sdl3-rs/pull/406))
- Bump actions/checkout from 6.0.3 to 7.0.0 ([#405](https://github.com/vhspace/sdl3-rs/pull/405))
- Bump sdl3-sys and extension sys crates to latest ([#398](https://github.com/vhspace/sdl3-rs/pull/398))
- Bump actions/checkout from 6.0.2 to 6.0.3 ([#395](https://github.com/vhspace/sdl3-rs/pull/395))

## [0.18.4] - 2026-05-14

### <!-- 0 -->Added
- Steam controller grip buttons ([#385](https://github.com/vhspace/sdl3-rs/pull/385))
- Expose the api call: TTF_GetFontSize ([#382](https://github.com/vhspace/sdl3-rs/pull/382))

### <!-- 4 -->Dependencies
- Bump libc from 0.2.185 to 0.2.186 ([#370](https://github.com/vhspace/sdl3-rs/pull/370))
- Bump orhun/git-cliff-action from 4.7.1 to 4.8.0 ([#375](https://github.com/vhspace/sdl3-rs/pull/375))

## [0.18.3] - 2026-05-04

### <!-- 1 -->Changed
- Bump sdl3-sys to 0.6.5 (SDL 3.4.8) ([#379](https://github.com/vhspace/sdl3-rs/pull/379))

## [0.18.2] - 2026-05-03

### <!-- 0 -->Added
- Add bindings for Virtual joysticks in sdl3::joysticks ([#371](https://github.com/vhspace/sdl3-rs/pull/371))
- Add integer_x/y to Event::MouseWheel ([#360](https://github.com/vhspace/sdl3-rs/pull/360))

### <!-- 1 -->Changed
- Fix save_bmp_rw in surface.rs ([#372](https://github.com/vhspace/sdl3-rs/pull/372))
- Allow deps scope in PR title lint

### <!-- 2 -->Fixed
- One missing occurence of WindowEvent::Occluded ([#369](https://github.com/vhspace/sdl3-rs/pull/369))
- Pin windows = 0.62 to unify with wgpu-hal's gpu-allocator dx12 backend ([#373](https://github.com/vhspace/sdl3-rs/pull/373))
- Enable windows-core/std so wgpu-hal 29.0.1 compiles on Windows
- Prevent use-after-free in VertexInputState and GraphicsPipelineTargetInfo ([#338](https://github.com/vhspace/sdl3-rs/pull/338))

### <!-- 4 -->Dependencies
- Bump wgpu from 24.0.5 to 29.0.1
- Bump rand from 0.8.5 to 0.10.1
- Bump env_logger from 0.11.8 to 0.11.10 ([#344](https://github.com/vhspace/sdl3-rs/pull/344))
- Bump libc from 0.2.180 to 0.2.185 ([#364](https://github.com/vhspace/sdl3-rs/pull/364))
- Bump objc2 from 0.6.3 to 0.6.4 ([#339](https://github.com/vhspace/sdl3-rs/pull/339))
- Bump sdl3-main from 0.6.0 to 0.6.2 ([#345](https://github.com/vhspace/sdl3-rs/pull/345))
- Bump sdl3-image-sys ([#354](https://github.com/vhspace/sdl3-rs/pull/354))
- Bump bitflags from 2.10.0 to 2.11.1 ([#366](https://github.com/vhspace/sdl3-rs/pull/366))
- Bump sdl3-sys from 0.6.0+SDL-3.4.0 to 0.6.3+SDL-3.4.4 ([#367](https://github.com/vhspace/sdl3-rs/pull/367))
- Bump softprops/action-gh-release from 2.6.1 to 3.0.0 ([#363](https://github.com/vhspace/sdl3-rs/pull/363))

## [0.18.1] - 2026-04-12

### <!-- 2 -->Fixed
- Harden CI/CD workflows and add security policies ([#361](https://github.com/vhspace/sdl3-rs/pull/361))

### <!-- 5 -->Documentation
- Mark SDL_mixer as supported in extension libraries table

## [0.18.0] - 2026-04-09

### <!-- 0 -->Added
- Mixer advanced API surface ([#357](https://github.com/vhspace/sdl3-rs/pull/357))
- Add SDL3_mixer support ([#356](https://github.com/vhspace/sdl3-rs/pull/356))
- Add window_id to finger touch events ([#351](https://github.com/vhspace/sdl3-rs/pull/351))
- Add sdl3::event::WindowEvent::Occluded ([#347](https://github.com/vhspace/sdl3-rs/pull/347))
- Added SDL_CreateGPUDeviceWithProperties support. ([#335](https://github.com/vhspace/sdl3-rs/pull/335))

### <!-- 1 -->Changed
- Better crate description ([#349](https://github.com/vhspace/sdl3-rs/pull/349))
- Expose 'available_bytes' from base_stream in AudioStreamWithCallback as well as the underlying sdl sys stream ([#327](https://github.com/vhspace/sdl3-rs/pull/327))
- Add Windows to build matrix ([#317](https://github.com/vhspace/sdl3-rs/pull/317))
- Bump wgpu from 24.0.5 to 28.0.0 ([#313](https://github.com/vhspace/sdl3-rs/pull/313)) ([#318](https://github.com/vhspace/sdl3-rs/pull/318))
- Replace lazy_static with std ([#315](https://github.com/vhspace/sdl3-rs/pull/315))

### <!-- 2 -->Fixed
- Remove unsafe transmutes and improve type safety ([#311](https://github.com/vhspace/sdl3-rs/pull/311))
- Address wait_timeout_iter feedback from #310 ([#312](https://github.com/vhspace/sdl3-rs/pull/312))

### <!-- 4 -->Dependencies
- Bump wgpu from 24.0.5 to 28.0.0 ([#313](https://github.com/vhspace/sdl3-rs/pull/313))

## [0.17.3] - 2026-01-11

### <!-- 1 -->Changed
- Document the `main` feature ([#305](https://github.com/vhspace/sdl3-rs/pull/305))

### <!-- 2 -->Fixed
- Resolve clippy warnings across codebase ([#309](https://github.com/vhspace/sdl3-rs/pull/309))
- Use Duration for wait_timeout_iter and track total elapsed time ([#310](https://github.com/vhspace/sdl3-rs/pull/310))
- Restore audio-queue-squarewave and audio-wav examples ([#308](https://github.com/vhspace/sdl3-rs/pull/308))

### <!-- 4 -->Dependencies
- Bump libc from 0.2.179 to 0.2.180 ([#307](https://github.com/vhspace/sdl3-rs/pull/307))

## [0.17.2] - 2026-01-08

### <!-- 1 -->Changed
- Make Event::to_ll public ([#304](https://github.com/vhspace/sdl3-rs/pull/304))

### <!-- 2 -->Fixed
- Add compile error for non-functional gfx feature ([#303](https://github.com/vhspace/sdl3-rs/pull/303))
- Add explicit lifetimes to Texture return types ([#302](https://github.com/vhspace/sdl3-rs/pull/302))

## [0.17.1] - 2026-01-07

### <!-- 0 -->Added
- Add support for sdl3-main ([#298](https://github.com/vhspace/sdl3-rs/pull/298))
- Added support for window progress value API ([#294](https://github.com/vhspace/sdl3-rs/pull/294))

### <!-- 1 -->Changed
- Add CLAUDE.local.md to gitignore

### <!-- 2 -->Fixed
- Align Keycode with SDL3's u32 representation ([#296](https://github.com/vhspace/sdl3-rs/pull/296))
- Add explicit lifetime annotations ([#293](https://github.com/vhspace/sdl3-rs/pull/293))

### <!-- 4 -->Dependencies
- Bump libc from 0.2.178 to 0.2.179 ([#299](https://github.com/vhspace/sdl3-rs/pull/299))

## [0.17.0] - 2026-01-01

### <!-- 0 -->Added
- Add AudioStream::device_paused tests
- Expand AudioStream tests
- Add AudioStream::device_paused
- Surface SDL audio device info
- Expose SDL3 audio stream controls
- Expose SDL_GetCurrentDirectory ([#278](https://github.com/vhspace/sdl3-rs/pull/278))
- Add lifetime to TextureSamplerBinding ([#273](https://github.com/vhspace/sdl3-rs/pull/273))

### <!-- 1 -->Changed
- Ignores
- Update to sdl3-sys 0.6 ([#286](https://github.com/vhspace/sdl3-rs/pull/286))
- Merge pull request #284 from vhspace/test/audio-device-dummy
- Merge remote-tracking branch 'origin/master' into test/audio-device-dummy
- Merge
- Run tests under xvfb x11 driver
- Fix tests job indentation
- Run tests under xvfb with dummy video
- Ensure tests use bundled SDL
- Merge remote-tracking branch 'origin/master' into ci-test-matrix
- Add feature-specific tests
- Revert "ci: build image feature"
- Build image feature
- Merge pull request #283 from vhspace/feature/audio-stream-tests
- Merge pull request #282 from vhspace/doc/fix-metal-view-doc
- Merge pull request #281 from vhspace/feature/audio-stream-device-paused
- Merge pull request #280 from vhspace/feature/audio-device-query
- Merge pull request #279 from vhspace/feature/audio-stream-extras
- Run tests under xvfb ([#276](https://github.com/vhspace/sdl3-rs/pull/276))
- CI tests ([#275](https://github.com/vhspace/sdl3-rs/pull/275))

### <!-- 2 -->Fixed
- Allow window test to skip in headless env
- Skip renderer test without video device
- Skip clipboard when video device missing
- Align doctest examples with current API
- Align doctest examples with current API ([#274](https://github.com/vhspace/sdl3-rs/pull/274))

### <!-- 4 -->Dependencies
- Bump peter-evans/create-pull-request from 7 to 8 ([#269](https://github.com/vhspace/sdl3-rs/pull/269))
- Bump libc from 0.2.177 to 0.2.178 ([#264](https://github.com/vhspace/sdl3-rs/pull/264))
- Bump sdl3-sys from 0.5.10+SDL3-3.2.26 to 0.5.11+SDL3-3.2.28 ([#266](https://github.com/vhspace/sdl3-rs/pull/266))

### <!-- 5 -->Documentation
- Fix repository link in README ([#290](https://github.com/vhspace/sdl3-rs/pull/290))
- Clarify feature flags ([#285](https://github.com/vhspace/sdl3-rs/pull/285))
- Fix metal_view documentation typo

## [0.16.4] - 2025-12-28

### <!-- 0 -->Added
- Derive Default for Color ([#272](https://github.com/vhspace/sdl3-rs/pull/272))
- Added SDL_SetWindowHitTest wrapper ([#268](https://github.com/vhspace/sdl3-rs/pull/268))
- Add SDL_SetAudioStreamGain ([#267](https://github.com/vhspace/sdl3-rs/pull/267))

### <!-- 2 -->Fixed
- Implemented Error for FileSystemError ([#265](https://github.com/vhspace/sdl3-rs/pull/265))
- Don't unwrap keycode and pass directly the Option. ([#263](https://github.com/vhspace/sdl3-rs/pull/263))

### <!-- 4 -->Dependencies
- Bump actions/cache from 4 to 5 ([#270](https://github.com/vhspace/sdl3-rs/pull/270))
- Bump actions/checkout from 5 to 6 ([#261](https://github.com/vhspace/sdl3-rs/pull/261))

## [0.16.2] - 2025-11-16

### <!-- 0 -->Added
- Add bitflags type (`WindowFlags`) for SDL_WindowFlags ([#252](https://github.com/vhspace/sdl3-rs/pull/252))
- Make draw_rect consistent with fill_rect generic parameter ([#253](https://github.com/vhspace/sdl3-rs/pull/253))

### <!-- 1 -->Changed
- 41:18.325143356Z INFO  sanzu::client_sdl2] Map video memory ([#257](https://github.com/vhspace/sdl3-rs/pull/257))

### <!-- 2 -->Fixed
- Correct previous attempt to fix EventWatch soundness hole ([#259](https://github.com/vhspace/sdl3-rs/pull/259))
- Add Send + Sync bounds for EventWatch to avoid soundness hole ([#256](https://github.com/vhspace/sdl3-rs/pull/256))
- Avoid segfault when device is drop after window ([#255](https://github.com/vhspace/sdl3-rs/pull/255))

### <!-- 4 -->Dependencies
- Bump bitflags from 2.9.4 to 2.10.0 ([#249](https://github.com/vhspace/sdl3-rs/pull/249))
- Bump sdl3-sys from 0.5.7+SDL3-3.2.24 to 0.5.10+SDL3-3.2.26 ([#251](https://github.com/vhspace/sdl3-rs/pull/251))

## [0.16.1] - 2025-10-17

### <!-- 0 -->Added
- Added EventSubsystem::set_event_enabled and EventSubsystem::event_enable. ([#237](https://github.com/vhspace/sdl3-rs/pull/237))

## [0.16.0] - 2025-10-17

### <!-- 0 -->Added
- Add draw_debug_text() ([#233](https://github.com/vhspace/sdl3-rs/pull/233))

### <!-- 1 -->Changed
- Update deps
- Remove rust cache ([#245](https://github.com/vhspace/sdl3-rs/pull/245))
- Automate changelog generation ([#231](https://github.com/vhspace/sdl3-rs/pull/231))

### <!-- 2 -->Fixed
- Change acquire_swapchain_texture to return an Option<Texture> ([#240](https://github.com/vhspace/sdl3-rs/pull/240))

## [0.15.1] - 2025-09-14

### <!-- 0 -->Added
- Add basic TTF_TextEngine wrapper ([#221](https://github.com/vhspace/sdl3-rs/pull/221))
- Add set_scale_mode and scale_mode to unsafe Texture ([#224](https://github.com/vhspace/sdl3-rs/pull/224))

### <!-- 1 -->Changed
- Bump minor version, sort of breaking changes
- Update log enums ([#222](https://github.com/vhspace/sdl3-rs/pull/222))
- Add lint pr title workflow ([#229](https://github.com/vhspace/sdl3-rs/pull/229))
- Remove build cache ([#228](https://github.com/vhspace/sdl3-rs/pull/228))

### <!-- 2 -->Fixed
- Expose viewport wrapper publicly ([#227](https://github.com/vhspace/sdl3-rs/pull/227))

### <!-- 3 -->Removed
- Remove PixelFormatEnum ([#223](https://github.com/vhspace/sdl3-rs/pull/223))

### <!-- 4 -->Dependencies
- Bump actions/checkout from 4 to 5 ([#211](https://github.com/vhspace/sdl3-rs/pull/211))
- Bump bitflags from 2.9.1 to 2.9.4 ([#225](https://github.com/vhspace/sdl3-rs/pull/225))
- Bump amannn/action-semantic-pull-request from 5 to 6 ([#230](https://github.com/vhspace/sdl3-rs/pull/230))

## [0.14.42] - 2025-09-04

### <!-- 4 -->Dependencies
- Bump sdl3-sys from 0.5.0+SDL3-3.2.12 to 0.5.5+SDL3-3.2.22 ([#226](https://github.com/vhspace/sdl3-rs/pull/226))

## [0.14.41] - 2025-08-24

### <!-- 0 -->Added
- Add Viewport wrapper and RenderPass::set_scissor ([#220](https://github.com/vhspace/sdl3-rs/pull/220))
- Add fence and blit operations ([#218](https://github.com/vhspace/sdl3-rs/pull/218))

## [0.14.40] - 2025-08-18

### <!-- 0 -->Added
- Added IOStream::from_vec.

### <!-- 1 -->Changed
- Rework checks workflows ([#203](https://github.com/vhspace/sdl3-rs/pull/203))
- Replace unsound gpu enums with wrapper structs ([#200](https://github.com/vhspace/sdl3-rs/pull/200))
- Fix GPU compute pass binding count and expose storage bindings ([#199](https://github.com/vhspace/sdl3-rs/pull/199))

### <!-- 2 -->Fixed
- Use new enum format ([#202](https://github.com/vhspace/sdl3-rs/pull/202))
- Allow to bind samplers for compute pass ([#201](https://github.com/vhspace/sdl3-rs/pull/201))

### <!-- 4 -->Dependencies
- Bump libc from 0.2.172 to 0.2.174 ([#210](https://github.com/vhspace/sdl3-rs/pull/210))
- Bump bitflags from 2.9.0 to 2.9.1 ([#207](https://github.com/vhspace/sdl3-rs/pull/207))
- Bump actions/cache from 3 to 4 ([#208](https://github.com/vhspace/sdl3-rs/pull/208))

[unreleased]: https://github.com/vhspace/sdl3-rs/compare/v0.24.0...HEAD
[0.24.0]: https://github.com/vhspace/sdl3-rs/compare/v0.23.0...v0.24.0
[0.23.0]: https://github.com/vhspace/sdl3-rs/compare/v0.22.1...v0.23.0
[0.22.1]: https://github.com/vhspace/sdl3-rs/compare/v0.22.0...v0.22.1
[0.22.0]: https://github.com/vhspace/sdl3-rs/compare/v0.20.0...v0.22.0
[0.20.0]: https://github.com/vhspace/sdl3-rs/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/vhspace/sdl3-rs/compare/v0.18.4...v0.19.0
[0.18.4]: https://github.com/vhspace/sdl3-rs/compare/v0.18.3...v0.18.4
[0.18.3]: https://github.com/vhspace/sdl3-rs/compare/v0.18.2...v0.18.3
[0.18.2]: https://github.com/vhspace/sdl3-rs/compare/v0.18.1...v0.18.2
[0.18.1]: https://github.com/vhspace/sdl3-rs/compare/v0.18.0...v0.18.1
[0.18.0]: https://github.com/vhspace/sdl3-rs/compare/v0.17.3...v0.18.0
[0.17.3]: https://github.com/vhspace/sdl3-rs/compare/v0.17.2...v0.17.3
[0.17.2]: https://github.com/vhspace/sdl3-rs/compare/v0.17.1...v0.17.2
[0.17.1]: https://github.com/vhspace/sdl3-rs/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/vhspace/sdl3-rs/compare/v0.16.4...v0.17.0
[0.16.4]: https://github.com/vhspace/sdl3-rs/compare/v0.16.2...v0.16.4
[0.16.2]: https://github.com/vhspace/sdl3-rs/compare/v0.16.1...v0.16.2
[0.16.1]: https://github.com/vhspace/sdl3-rs/compare/v0.16.0...v0.16.1
[0.16.0]: https://github.com/vhspace/sdl3-rs/compare/v0.15.1...v0.16.0
[0.15.1]: https://github.com/vhspace/sdl3-rs/compare/v0.14.42...v0.15.1
[0.14.42]: https://github.com/vhspace/sdl3-rs/compare/v0.14.41...v0.14.42
[0.14.41]: https://github.com/vhspace/sdl3-rs/compare/v0.14.40...v0.14.41
[0.14.40]: https://github.com/vhspace/sdl3-rs/compare/v0.14.36...v0.14.40

<!-- generated by git-cliff -->
