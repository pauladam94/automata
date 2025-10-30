
# Automata for Gaëtan


Rust wasm plugin example

This is a bare-bone typst plugin, written in Rust. It uses the wasm-minimal-protocol crate to easily define plugin functions.
Compile

To compile this example, you need to have a working Rust toolchain. Then we need to install the wasm32-unknown-unknown target:

```
rustup target add wasm32-unknown-unknown
```

Then, build the crate with this target:

```
cargo build --release --target wasm32-unknown-unknown
cp ./target/wasm32-unknown-unknown/release/hello.wasm ./
```