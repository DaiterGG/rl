# rl

A minimal Bevy app with the built-in Bevy UI feature enabled. It opens a blank
black window on desktop and in the browser.

## Run on desktop

```powershell
cargo build
cargo run
```

## Run in a browser

Install Trunk once:

```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

Serve the app locally and open it in your browser:

```powershell
trunk serve --open
```

To make a release build for hosting, run `trunk build --release`. The static
site is written to `dist/` and must be served over HTTP; opening `index.html`
directly with `file://` will not load the WebAssembly app.
