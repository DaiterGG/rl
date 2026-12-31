# rl

A minimal Bevy app with the built-in Bevy UI feature enabled. It shows a
centered Start button on desktop and in the browser. Activating it closes the
menu and calls a placeholder for loading the first level.

## Run on desktop

```powershell
cargo build
cargo run
```

## Run the tile viewer

The tile viewer is a small standalone Rust program. It opens a window with a
randomly colored grid of 5x5 to 10x10 cells, plus Reset and zoom controls:

```powershell
cargo run --manifest-path tile_viewer/Cargo.toml
```

Each cell starts at about 10 pixels wide. Reset generates a new grid and cell
colors; the zoom buttons scale the cells.

## Run an integration scenario

Integration scenarios are available in debug desktop builds by passing
`--int-test <test_name>` to the game executable. Each scenario registers its
own systems and can request screenshots. For example:

```powershell
cargo run -- --int-test close-after-one-second
```

The scenario captures an initial screenshot. Screenshots are saved as PNG files
under `target/integration-tests/<run timestamp>/`. Scenarios can capture
additional screenshots by writing an `IntegrationScreenshot` message.

Without `--int-test`, integration scenario systems are not registered. The
integration scenario code is excluded from release and WebAssembly builds.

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
the release app. Keep the PowerShell window open while using it; press Ctrl+C
to stop the server. To build static files for hosting instead, run
`trunk build --release`. The site is written to `dist/` and must be served over
HTTP; opening `index.html` directly with `file://` will not load the
WebAssembly app.
