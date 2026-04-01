# Bridson's Blue Noise

Blue noise generator demo written with Bevy

See the corresponding blog post at [vitez.me/bridsons-blue-noise](//vitez.me/bridsons-blue-noise)

<img width="3176" height="1758" alt="image" src="https://github.com/user-attachments/assets/280d87ee-961b-4386-9a40-06a5bc42c3ec" />

To run the demo locally:

```sh
cargo run
```

To build for web:

```sh
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --out-dir ./web/out --target web ./target/wasm32-unknown-unknown/release/blue_noise_bevy.wasm
```

