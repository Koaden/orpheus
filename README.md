# Orpheus

Personal music player that streams audio from YouTube through yt-dlp. Written in Rust, CLI first, then a Tauri 2 app.

## Prerequisites (Windows, no WSL, no Docker)

| Tool | Role | Install |
|---|---|---|
| Rust (rustup, MSVC toolchain) | build | https://rustup.rs |
| Python 3.10+ | runs yt-dlp | `winget install Python.Python.3.13` |
| yt-dlp and ytmusicapi (Python libraries) | stream URLs and search | `python -m pip install -U -r requirements.txt` |
| Deno | JavaScript runtime required by yt-dlp for YouTube | `winget install DenoLand.Deno` |
| mpv | audio output of the CLI | `winget install shinchiro.mpv` |

`python` and `mpv` must be on the `PATH`.

## Layout

`core/` holds the three layers shared by every app, `apps/` what we run.

## Commands

```powershell
cargo run -p orpheus-cli
```

Then type `help`. A first session: `search around the world`, `play 1`, `next`, `queue`, `quit`.

```powershell
cargo test
```

```powershell
cargo clippy --all-targets -- -D warnings
```

```powershell
cargo fmt
```

```powershell
python -m unittest discover -s tests/python
```

Python lint and format, and the dependency audit:

```powershell
python -m pip install -r requirements-dev.txt
```

```powershell
ruff check .
```

```powershell
ruff format .
```

```powershell
cargo install cargo-deny --locked
```

```powershell
cargo deny check
```

## Android

Needs Android Studio (SDK and NDK), `rustup target add aarch64-linux-android`, `cargo install tauri-cli`, Python 3.13 on the PC, and the variables `JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`. The phone needs USB debugging.

From `apps/orpheus`:

```powershell
cargo tauri android build --debug --apk --target aarch64
```

```powershell
adb install -r gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
```

## Documentation

- [Product](docs/product.md): needs, scope, roadmap
- [Architecture](docs/architecture.md): layers, ports, rules

## Usage limits

Personal use. YouTube's terms of service do not allow this kind of access. Share the code, never the audio files, and do not host a server that redistributes streams.
