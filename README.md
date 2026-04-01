# Bridson's Blue Noise

See the corresponding blog post at [vitez.me/bridsons-blue-noise](//vitez.me/bridsons-blue-noise)

To run the demo locally:

```sh
cargo run
```

To build for web:

```sh
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --out-dir ./web/out --target web ./target/wasm32-unknown-unknown/release/blue_noise_bevy.wasm
```

