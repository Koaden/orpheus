# Orpheus

A personal music player that streams audio from YouTube through [yt-dlp](https://github.com/yt-dlp/yt-dlp). Written in Rust, with a terminal interface and a [Tauri 2](https://tauri.app) app for Windows and Android.

No account, no server: everyone runs their own copy.

## Status

Early stage, built from source. There are no releases yet.

| Interface | State |
|---|---|
| Terminal (Windows) | search, play, queue, shuffle, repeat, radio |
| Desktop app (Windows) | experimental, same features |
| Android app | experimental, same features, no notification or lock screen controls |

The apps' interface is in French only for now. What comes next is in the [roadmap](ROADMAP.md).

## Quick start (Windows)

| Tool | Role | Install |
|---|---|---|
| Rust (rustup, MSVC toolchain) | build | https://rustup.rs |
| Python 3.10+ | runs yt-dlp | `winget install Python.Python.3.13` |
| Deno | JavaScript runtime required by yt-dlp for YouTube | `winget install DenoLand.Deno` |
| mpv | audio output | `winget install shinchiro.mpv` |

`python` and `mpv` must be on the `PATH`. Then:

```powershell
git clone https://github.com/Koaden/orpheus.git
```

```powershell
cd orpheus
```

```powershell
python -m pip install -U -r requirements.txt
```

```powershell
cargo run -p orpheus-cli
```

A first session: `search around the world`, `play 1`, `next`, `queue`, `quit`. Type `help` for every command.

The desktop app needs the same tools:

```powershell
cargo run -p orpheus-app
```

When playback stops working, YouTube has usually changed something: update the Python libraries with the `pip install` command above.

## Android

Needs Android Studio (SDK and NDK), `rustup target add aarch64-linux-android`, `cargo install tauri-cli`, Python 3.13 on the computer, and the variables `JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`. The phone needs USB debugging.

From `apps/orpheus`:

```powershell
cargo tauri android build --debug --apk --target aarch64
```

```powershell
adb install -r gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
```

## Documentation

- [Product](docs/product.md): needs and scope
- [Roadmap](ROADMAP.md): done, next, later
- [Architecture](docs/architecture.md): layers, ports, rules
- [Contributing](CONTRIBUTING.md): build, test, propose a change

## Disclaimer

Orpheus is not affiliated with, or endorsed by, YouTube or Google. YouTube's terms of service do not allow this kind of access: you use it at your own risk and for personal use only. This repository hosts no audio. Do not use the code to redistribute streams or files.

## License

[GPL-3.0-or-later](LICENSE).
