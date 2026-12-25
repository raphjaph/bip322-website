# On macOS, Homebrew LLVM is needed to compile secp256k1-sys C code to wasm32.
llvm_bin := if os() == "macos" {
  `brew --prefix llvm 2>/dev/null || echo /opt/homebrew/opt/llvm` + "/bin/"
} else {
  ""
}
cc := env("CC", llvm_bin + "clang")
ar := env("AR", llvm_bin + "llvm-ar")

build:
  AR={{ar}} CC={{cc}} trunk build --release

run:
  AR={{ar}} CC={{cc}} trunk serve

clippy:
  cargo clippy --workspace --all-targets -- --deny warnings
  AR={{ar}} CC={{cc}} cargo clippy -p bip322-web --target wasm32-unknown-unknown --all-targets -- --deny warnings

test:
  cargo test -p bip322-core
  node --test crates/web/js/wallets.test.mjs

fmt:
  cargo fmt --all

ci: clippy test build
  cargo fmt --all -- --check

serve: build
  python3 -m http.server -b 127.0.0.1 -d dist 8888
