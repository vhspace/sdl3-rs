# Renderer examples

Ports of SDL's [renderer examples](https://github.com/libsdl-org/SDL/tree/main/examples/renderer).
The [examples index](../README.md#2d-rendering) says what each one shows. Run them from the
repository root:

```sh
cargo run --example renderer_01_change_the_color --features build-from-source
```

`renderer_06` to `renderer_09` also need the `unsafe_textures` feature:

```sh
cargo run --example renderer_06_textures_lifetime_solution --features build-from-source,unsafe_textures
```
