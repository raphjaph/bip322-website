# bip322.rs

The [bip322.rs](https://bip322.rs) site is a client-side Rust/WASM web app powered by [Leptos](https://leptos.dev), [Trunk](https://trunkrs.dev), and the [bip322](https://github.com/rust-bitcoin/bip322) Rust crate.

## Prerequisites

- Rust toolchain with the `wasm32-unknown-unknown` target:
  ```sh
  rustup target add wasm32-unknown-unknown
  ```
- [Trunk](https://trunkrs.dev):
  ```sh
  brew install trunk # or: cargo install --locked trunk
  ```
- LLVM / Clang (needed to compile `secp256k1-sys` to WASM):
  - macOS: `brew install llvm`
  - Debian/Ubuntu: `sudo apt-get install clang llvm`
- Node.js (optional, only used for zero-dependency wallet adapter unit tests in `just test`)

## Development

```sh
just run    # live-reloading dev server via trunk serve
just build  # optimized release bundle in ./dist
just test   # bip322-core unit tests + wallet adapter tests
just ci     # clippy, tests, release build, and fmt check
```
