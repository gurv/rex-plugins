# rex-plugins

```sh
rustup target add wasm32-wasip1
cargo build -p debug --target wasm32-wasip1 --release
ls -la target/wasm32-wasip1/release/debug.wasm
cargo test -p debug
```
