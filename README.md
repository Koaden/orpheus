# Orpheus

Personal music player that streams audio from YouTube through yt-dlp. Written in Rust, CLI first, then a Tauri 2 app.

## Prerequisites (Windows, no WSL, no Docker)

| Tool | Role | Install |
|---|---|---|
| Rust (rustup, MSVC toolchain) | build | https://rustup.rs |
| yt-dlp | search and stream URLs | `winget install yt-dlp.yt-dlp` |
| Deno | JavaScript runtime required by yt-dlp for YouTube | `winget install DenoLand.Deno` |
| mpv | audio output of the CLI | `winget install shinchiro.mpv` |

`yt-dlp` and `mpv` must be on the `PATH`.

## Layout

`core/` holds the three layers shared by every app, `apps/` what we run.

## Commands

```powershell
cargo run -p orpheus-cli
```

```powershell
cargo test
```

```powershell
cargo clippy --all-targets -- -D warnings
```

```powershell
cargo fmt
```

## Documentation

- [Product](docs/product.md): needs, scope, roadmap
- [Architecture](docs/architecture.md): layers, ports, rules

## Usage limits

Personal use. YouTube's terms of service do not allow this kind of access. Share the code, never the audio files, and do not host a server that redistributes streams.
