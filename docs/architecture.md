# Architecture

Hexagonal. One crate per layer, so the compiler enforces the dependency direction. `core/` is shared, `apps/` holds what we run.

| Crate | Holds | May depend on |
|---|---|---|
| `core/domain` | `models/` (`Track`, `PlayQueue`, business rules), `ports/`, `errors/` | nothing |
| `core/application` | use cases | domain |
| `core/infrastructure` | adapters (yt-dlp, mpv, later SQLite and sync) | domain |
| `apps/cli` | commands, output, wiring | all |
| `apps/orpheus` (M4) | Tauri app, desktop and Android | all |

## Ports

| Port | Purpose | Adapter |
|---|---|---|
| `TrackCatalog` | search, radio from a track | ytmusicapi (search), yt-dlp |
| `StreamResolver` | turn a track into a playable audio URL | yt-dlp |
| `AudioPlayer` | play, pause, status | mpv |
| `Randomness` | shuffle | fastrand |

Later milestones add their own ports (library storage, downloads, sync transport) when they start.

## Design
- One file per model, port and error. All tests live in the root `tests/` crate, one folder per layer, and only use public APIs.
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
- yt-dlp is used as a Python library in long-lived worker processes (`ytdlp/worker.py`), started with the app, so that requests do not pay for its loading.
- Streams come from the `visionos` client: Opus, no ad delay. Refusals (403) depend on the yt-dlp session (its cookies), not on the track: about one new session in five has nearly all its URLs refused, the others none. The worker checks each URL with the request the player will make, and changes session on a refusal. Last resort: the `tv_simply` client, lower quality (AAC) but neither refused nor delayed. A track the player still cannot play is retried once with it.
- Dead ends: the default client answers 403 for about 6 s (ad delay), and skipping the web page (`player_skip`) triggers YouTube's bot check.
- `Playback` caches stream URLs, resolves the search results and the next track ahead, and loads the radio in the background. A track that cannot be played is skipped, three failures in a row stop the queue.
- yt-dlp breaks when YouTube changes: keep every detail of it inside its adapter, and keep it up to date (`python -m pip install -U -r requirements.txt`).
