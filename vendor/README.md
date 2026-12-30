# Changed libraries

`iced_winit` 0.14.1, the part of [iced](https://github.com/iced-rs/iced) that opens the window, with
one correction. Its license is MIT, as in its `Cargo.toml`.

With Wayland, a window that a program resizes was still drawn at its old size, and stretched: the new
size is what `request_inner_size` returns, and iced threw it away
([issue 3156](https://github.com/iced-rs/iced/issues/3156)). The zoom needs it.

What differs is marked with `Thula:` in `src/lib.rs` and `src/window/state.rs`. With another version
of iced, look first whether the issue is closed: then delete this folder, and `[patch.crates-io]` in
`Cargo.toml`.
