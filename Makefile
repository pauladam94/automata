wasm:
	cargo build --release --target wasm32-unknown-unknown
	cp target/wasm32-unknown-unknown/release/wasm_layer.wasm typst_package/automata.wasm 