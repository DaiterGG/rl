# rl

A minimal Bevy app with the built-in Bevy UI feature enabled. It shows a
centered Start button on desktop and in the browser. Activating it closes the
menu and calls a placeholder for loading the first level.

## Run on desktop

```powershell
cargo build
cargo run
```

Cargo's build script applies values from `tuning-pending.json` to the matching
defaults in `src/tuning.rs`, then clears the file after a successful apply.
Missing or empty files are ignored.

## Run in a browser

Install Trunk once:

```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

Serve the app locally and open it in your browser:

```powershell
.\build-and-open.ps1
```

The script checks for Trunk and the WebAssembly target, then builds and serves
the release app. Cargo applies pending tuning values during that build. Keep
the PowerShell window open while using it; press Ctrl+C to stop the server. To
build static files for hosting instead, run `trunk build --release`; Cargo
applies pending values automatically. The site is written to `dist/` and must
be served over HTTP; opening `index.html` directly with `file://` will not load
the WebAssembly app.
