# Architecture

Hexagonal. One crate per layer, so the compiler enforces the dependency direction. `core/` is shared, `apps/` holds what we run.

| Crate | Holds | May depend on |
|---|---|---|
| `core/domain` | `Track`, `PlayQueue`, ports, domain errors | nothing |
| `core/application` | use cases | domain |
| `core/infrastructure` | adapters (yt-dlp, mpv, later SQLite and sync) | domain |
| `apps/cli` | commands, output, wiring | all |
| `apps/orpheus` (M4) | Tauri app, desktop and Android | all |

## Ports

| Port | Purpose | Adapter |
|---|---|---|
| `TrackCatalog` | search, radio from a track | yt-dlp |
| `StreamResolver` | turn a track into a playable audio URL | yt-dlp |
| `AudioPlayer` | play, pause, status | mpv |
| `Randomness` | shuffle | fastrand |

Later milestones add their own ports (library storage, downloads, sync transport) when they start.

## Design
- A use case is a struct receiving its ports, with a `run` method. No bus. `Playback` is the exception: a listening session keeps a state between actions, so it has one method per action.
- Ports are traits, used through generics. `dyn` only when the implementation is chosen at run time.
- Synchronous code, threads for what runs aside. `async`, if sync needs it, stays inside its adapter.
- A track has its own id, derived from its first source, so the source can be replaced later.
- Playback rules live in `PlayQueue`: start position, shuffle, repeat one, end of queue (radio by default, stop, repeat).

## Local-first sync (M3 and M6)
- Every device holds a full copy. There is no server and no account.
- Each change is an event in an append-only log: track added to or removed from a playlist, track listened (when, how long). State is rebuilt from the log.
- Devices are paired once, then exchange the events they miss when both are on the same network.
- Events carry a unique id and a device id, so merging is idempotent. Ordering must not rely on device clocks alone: to be designed in M3.
- Listens are logged from the first version of the library, otherwise history is lost.
- Downloaded files are not synced.
- The log is the reference. State tables are updated in the same transaction and can be rebuilt from it.

## Rules
- Stream URLs expire and are usually bound to the client IP: resolve at play time, never store them. Resolve the next track of the queue ahead of time.
- Errors: `thiserror` in domain and application, `anyhow` in the CLI. No `unwrap`.
- Tests: one per business rule, in-memory fakes for ports. Adding a port means adding its fake in the same change.
- yt-dlp breaks when YouTube changes: keep every detail of it inside its adapter, and keep it up to date (`yt-dlp -U` or `winget upgrade`).
