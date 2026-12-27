# Architecture

Hexagonal. One crate per layer, so the compiler enforces the dependency direction.

| Crate | Holds | May depend on |
|---|---|---|
| `orpheus-domain` | `Track`, `PlayQueue`, ports, domain errors | nothing |
| `orpheus-application` | use cases (search, play) | domain |
| `orpheus-infrastructure` | yt-dlp and mpv adapters | domain |
| `orpheus-cli` | argument parsing, output, wiring | all |

## Ports

| Port | Purpose | First adapter |
|---|---|---|
| `TrackCatalog` | search tracks | yt-dlp |
| `StreamResolver` | turn a track into a playable audio URL | yt-dlp |
| `AudioPlayer` | play that URL | mpv |

## Rules
- Stream URLs expire and are usually bound to the client IP: resolve at play time, never store them. Resolve the next track of the queue ahead of time.
- Errors: `thiserror` in domain and application, `anyhow` in the CLI. No `unwrap`.
- Tests: one per business rule, in-memory fakes for ports. Adding a port means adding its fake in the same change.
- yt-dlp breaks when YouTube changes: keep every detail of it inside its adapter, and keep it up to date (`yt-dlp -U` or `winget upgrade`).
