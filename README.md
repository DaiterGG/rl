# rl

A minimal Bevy app with the built-in Bevy UI feature enabled. It shows a
centered Start button on desktop and in the browser. Activating it closes the
menu and calls a placeholder for loading the first level.

## Run on desktop

```powershell
cargo build
cargo run
```

## Run an integration scenario

Integration scenarios are available in debug desktop builds by passing
`--int-test <test_name>` to the game executable. Each scenario registers its
own systems. For example, to close the game one second after startup:

```powershell
cargo run -- --int-test close-after-one-second
```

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

## Audio bitrate listening quiz

The local listening quiz uses the ten WAV tracks in
`~/Work/free-cc-wav-sampler`. Generate MP3 versions at 320, 192, 128, and
64 kbps, then serve the quiz with byte-range audio streaming:

```sh
./scripts/prepare-audio-quiz.sh
python3 scripts/serve-audio-quiz.py
```

Open `http://127.0.0.1:8000/`. Set `AUDIO_DATA_DIR` to use a different dataset
directory. The quiz keeps the original WAVs unchanged and uses a shuffled
two-sample comparison for each of the ten tracks.
The MP3 variants are cached on disk; the quiz only streams them, and rerunning
the encoder reuses existing non-empty files.
