# Contributing

Bug reports, missing bindings, docs fixes and examples are all welcome. For anything that changes
the public API, an issue or a draft PR to talk it over first saves rework. The
[Road to 1.0](https://github.com/vhspace/sdl3-rs/issues/576) issue lists the API changes that
are already being discussed.

## Building

Build with `--features build-from-source`. It compiles the SDL version pinned by `Cargo.lock`, so
your results match CI and don't depend on whatever SDL is installed. You need CMake, a C compiler
and, on Linux, the
[SDL build dependencies](https://github.com/libsdl-org/SDL/blob/main/docs/README-linux.md#build-dependencies).
The exact package list CI installs on Ubuntu is in
[`.github/actions/install-linux-deps`](.github/actions/install-linux-deps/action.yml).

The first build compiles SDL, which takes a while. Later builds reuse it.

## Checks

CI runs rustfmt, clippy and the tests on every pull request. Before pushing, run:

```sh
cargo fmt --check
cargo clippy --features build-from-source --all-targets -- -D warnings
cargo test --features build-from-source
```

If the change touches feature-gated code, add the feature, for example
`--features build-from-source,ttf`. CI runs clippy with most of the optional features, one at a
time.

`cargo test` also runs the doc examples and compiles the Rust code in the README, so both have
to keep building.

Things to know about the CI checks:

- Clippy warnings fail the build. CI pins clippy to one Rust release, the `toolchain` of the
  clippy job in [`checks.yml`](.github/workflows/checks.yml). Another toolchain can report
  different lints. If CI and your machine disagree, install that release and run
  `cargo +<version> clippy` with the same arguments.
- The tests open windows and audio devices. On a machine without a display, run them under
  Xvfb with SDL's dummy audio driver, like CI:

  ```sh
  SDL_VIDEODRIVER=x11 SDL_AUDIODRIVER=dummy xvfb-run --auto-servernum \
      cargo test --features build-from-source
  ```

- The library has to build on Rust 1.85, the `rust-version` in `Cargo.toml`. CI checks it with
  `cargo +1.85 check --lib`. Examples and tests can use newer Rust.
- With `unsafe_textures` enabled, `Texture` is a different type, and several items in
  `src/sdl3/render.rs` exist twice behind `cfg`. A change to one usually needs the same change
  to the other, and a clippy run with
  `--features build-from-source,unsafe_textures`.

## Pull requests

Keep them small and about one thing. PRs are squash-merged and the changelog is generated from
the resulting commit subjects, so the PR title has to follow
[Conventional Commits](https://www.conventionalcommits.org/):

```
fix(render): restore the previous target with unsafe_textures
feat(gpu): add texture downloads
docs: fix broken links in the event docs
```

The scope is optional. When there is one, it has to be on the list in
[`lint_pr_title.yml`](.github/workflows/lint_pr_title.yml), which is mostly the module names.
If the PR has a single commit, give that commit the same subject: GitHub uses it for the squash
in place of the PR title.

A second check compares the public API with the base branch using
[cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks). If the change breaks
the API on purpose, put `!` before the colon in the title, for example `feat(audio)!: ...`.
Otherwise the check fails.

Don't edit `CHANGELOG.md`. It is generated from the commit history.

## Adding bindings

- New wrappers go next to the SDL API they wrap. Most modules are named after an SDL header:
  `SDL_render.h` is `render`, `SDL_gpu.h` is `gpu`, and so on.
- Add `#[doc(alias = "SDL_FunctionName")]` to each wrapper, so searching the docs for the C name
  finds it.
- The safe API shouldn't let callers cause undefined behaviour. If a wrapper can't guarantee that,
  make it `unsafe` and say what the caller has to uphold.
- An example under `examples/` or a test under `tests/` for new functionality is appreciated.
  Examples that need an optional feature get a `[[example]]` entry with `required-features` in
  `Cargo.toml`, and every example gets a row in [`examples/README.md`](examples/README.md).

## Security

Please report vulnerabilities privately. See [SECURITY.md](SECURITY.md).
