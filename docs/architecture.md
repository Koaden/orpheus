# Architecture

Hexagonal. One crate per layer, so the compiler enforces the dependency direction. `core/` is shared, `apps/` holds what we run.

| Crate | Holds | May depend on |
|---|---|---|
| `core/domain` | `models/` (`Track`, `Queue`, business rules), `ports/`, `errors/` | nothing |
| `core/application` | use cases | domain |
| `core/infrastructure` | adapters (yt-dlp, mpv, SQLite, the local network) | domain |
| `apps/orpheus` | Tauri app, Android and desktop: commands, views, page in `ui/`, wiring | all |

## Ports

| Port | Purpose | Adapter |
|---|---|---|
| `TrackCatalog` | search, radio of a track or of an album | ytmusicapi (search), yt-dlp |
| `Discography` | the page of an artist, of an album | ytmusicapi |
| `GenreGuide` | the playlists of each genre holding some artists, their tracks | ytmusicapi |
| `StreamResolver` | turn a track into a playable audio URL | yt-dlp |
| `AudioPlayer` | play, pause, seek, position, status | mpv (Windows), ExoPlayer (Android) |
| `VolumeControl` | volume of a player that has its own | mpv (on Android the phone sets it) |
| `Randomness` | shuffle | fastrand |
| `ListeningHistory` | keep what was listened to | SQLite |
| `VolumeMemory` | keep the chosen volume | SQLite |
| `ResumeMemory` | keep the track last heard and where it was | SQLite |
| `SuggestionCache` | keep the suggested albums and the mixes opened | SQLite |
| `PlaylistLibrary` | keep the playlists, their tracks and their pictures | SQLite |
| `CollectionLibrary` | keep the artists followed and the albums saved | SQLite |
| `TrackFiles` | fetch, measure and delete the audio of a track | yt-dlp |
| `DownloadLibrary` | keep which tracks are on the device | SQLite |
| `LyricsSource` | find the lyrics of a track | LRCLIB, then YouTube Music when it has nothing, both asked by the Python workers |
| `LyricsLibrary` | keep the lyrics of the downloaded tracks | SQLite |
| `EventLog` | tell what is known, give what another device misses, merge what it sends | SQLite |
| `DeviceRegistry` | keep this device's id and the paired ones | SQLite |
| `PlayerControl` | hand over or play what a paired device asks | the app, on the session |
| `PeerNetwork`, `PeerChannel` | find a paired device or one showing a code, and talk to it privately | UDP discovery, TCP, Noise, SPAKE2 |

## Design
- One file per model, port and error. The tests of the three layers live in the root `tests/` crate, one folder per layer, and only use public APIs. What the app sends the page is private to it, and tested next to it (`view/tests.rs`, `failure/tests.rs`).
- A use case is a struct receiving its ports. No bus. It may have several methods when they share a state.
- Ports are traits, used through generics. `dyn` only when the implementation is chosen at run time.
- Synchronous code, threads for what runs aside.
- A track has its own id, derived from its first source, so the source can be replaced later.
- A value that has a rule cannot be built around it: blank identifiers, blank playlist names, oversized pictures. What the liked songs refuse is told by `PlaylistId`.
- Queue rules live in `Queue`: start position, tracks added by hand (played before the rest, left out of the shuffle), shuffle, repeat (off, all, one). With repeat off, the radio follows the last track.
- The radio is asked three tracks ahead, from what the listener started, never from what it brought: the mix of the album they share, or else the mixes of the last one and two others, one track of each in turn. `Taste`, told from likes and listens, leaves out what is skipped and moves up what is liked. Offline it is picked from the downloads.
- Suggestions come from the artists listened to most. Genre mixes are the YouTube Music playlists of each genre holding most of those artists, looked for in the background and kept a week. A mix is asked when first opened and kept a day; its page shows it before anything plays, and can keep it as a playlist, tied to it by a `MixLink` that gives it the cover of the mix. The albums are shown from what is kept, more of them than are offered so that one played or saved is replaced at once, and asked again after a week or when the artists change. What the listener sees of this is in [product](product.md#when-suggestions-change).

## Naming
The same word in every layer.

| Kind | Name | Example |
|---|---|---|
| Domain model | the noun | `Track`, `Queue`, `Volume` |
| Use case | verb and noun | `SearchTracks`, `PlayTrack`, `PlayQueue` |
| Port | the capability | `AudioPlayer`, `Randomness` |
| Adapter | technology and port | `MpvAudioPlayer`, `ExoAudioPlayer`, `SystemRandomness` |

`YtDlp` fills two ports with one process, so it keeps its own name.

## Use cases
`Session` is what the app drives: it ties the use cases together where one needs what another holds. The app reaches through it for what concerns one use case only (`play_track`, `browsing`, `playlists`, `collection`, `on_device`, all read only but the track being heard). Its code is split by subject: playing (`session/playing.rs`), what is kept between launches (`session/listening.rs`), the rest in `session.rs`. A platform names what the session is built on by implementing `Ports`.

```mermaid
flowchart TD
    App[app] --> Session
    App --> DownloadTracks
    App --> SyncDevices
    SyncDevices --> EventLog
    SyncDevices --> DeviceRegistry
    SyncDevices --> PeerNetwork
    Session --> Browsing
    Session --> EditPlaylists
    Session --> EditCollection
    Session --> OnDevice
    Session --> PlayQueue
    Session --> LogListens
    Session --> KeepResumePoint
    Session --> Suggest
    Suggest --> TrackCatalog
    Suggest --> Discography
    Suggest --> SuggestionCache
    Browsing --> SearchTracks
    Browsing --> Discography
    SearchTracks --> TrackCatalog
    EditPlaylists --> PlaylistLibrary
    EditCollection --> CollectionLibrary
    OnDevice --> DownloadLibrary
    PlayQueue -->|starts a track| PlayTrack
    PlayQueue --> Queue
    PlayQueue --> Radio
    PlayTrack --> FailureStreak
    PlayTrack --> StreamCache
    PlayTrack --> AudioPlayer
    StreamCache --> LocalFirst
    LocalFirst --> DownloadLibrary
    LocalFirst --> StreamResolver
    LogListens --> ListeningHistory
    KeepResumePoint --> ResumeMemory
    DownloadTracks --> TrackFiles
    DownloadTracks --> DownloadLibrary
    DownloadTracks --> LyricsSource
    DownloadTracks --> LyricsLibrary
    App --> ReadLyrics
    ReadLyrics --> LyricsSource
    ReadLyrics --> LyricsLibrary
    ReadLyrics --> DownloadLibrary
```

| Use case | Does |
|---|---|
| `Browsing` | searches, and opens the pages of artists and albums. Remembers the last ones shown |
| `SearchTracks` | searches the catalog |
| `EditPlaylists` | creates, renames and deletes playlists, adds, moves and removes their tracks, gives them a picture or their own shuffle, and lists them |
| `EditCollection` | follows artists and saves albums |
| `OnDevice` | tells what is downloaded or on its way, and what to download for a list to stay on the device |
| `DownloadTracks` | keeps tracks on the device, and removes them. Run outside the session, which stays free while one downloads |
| `SyncDevices` | pairs devices and exchanges the events each misses. Run outside the session |
| `ReadLyrics` | gives the lyrics of a track, those kept first. Keeps them for a downloaded track. Run outside the session |
| `LocalFirst` | a `StreamResolver` that answers with the downloaded file when there is one (decorator) |
| `LogListens` | looks at the player regularly and puts what was heard into the history |
| `KeepResumePoint` | keeps where the listening is, to resume at the next launch |
| `Radio` | brings what follows the queue, from the catalog in the background or from the downloads |
| `Suggest` | offers mixes and albums. What is asked of the catalog is run outside the session |
| `PlayQueue` | chooses which track: play, add, next, previous, end of track, shuffle, repeat, radio |
| `PlayTrack` | makes one track heard: start, pause, seek, stop, position, volume |

## Offline
The app tells the session when the network goes and comes back. Offline, only the downloaded tracks start, and the queue skips the others (`PlayTrack`).

## Errors
Each layer says what failed with its own type. Whoever shows it never reads the message: `Problem` sorts every error into the few things a listener can be told, the app sends its code with the message (`failure.rs`), and the page has its own words for each code, in one catalog per language (`ui/js/texts-en.js`, `texts-fr.js`). Tests check that none is missing and that the catalogs match.

## Local-first sync
- Every device holds a full copy. There is no server and no account.
- Each change is an event in an append-only log: playlists, likes, follows, saved albums, listens, recent plays and searches. State is rebuilt from the log.
- Devices are paired once: one shows a six digit code, the other types it. SPAKE2 turns it into their key, so the code cannot be guessed from what is heard on the network. A code takes one attempt. Forgetting a device tells it to forget this one too, if it is around.
- Paired devices find each other by UDP broadcast and exchange under Noise the events they miss: as soon as something changes, every 15 seconds otherwise (every minute while none answers), and when the devices are listed. Each remembers the address the others were last at and calls it too, as a phone often filters broadcasts. Both must be open, on the same network.
- An event is identified by its device and its number there, so merging is idempotent. Events are ordered by a hybrid logical clock: the time of the change, never behind one already seen. Merging a change of the library replays the whole log in that order, in one transaction: the last change wins, and every device ends up with the same state.
- A track is among the recent ones, on every device, as soon as it is heard. A listen counts the time actually heard: pauses and jumps are left out. The one under way is held aside, and recorded at the next launch if the app was killed.
- Each device also tells the others what is on its player, outside the log. Nothing is taken without being asked: the listening that plays elsewhere is proposed (`Elsewhere`). Accepting it asks that device to hand over, which pauses it. Listening can also be sent to another device. A device obeys through `PlayerControl`, which the app implements on the session.
- Downloaded files, lyrics, volume and language stay on their device. A playlist kept whole on a device downloads what it receives.
- The log is the reference. State tables are updated in the same transaction and can be rebuilt from it.

## Rules
- Stream URLs expire and are usually bound to the client IP: resolve at play time, never store them. Resolve the next track of the queue ahead of time.
- Errors: `thiserror` in domain and application. No `unwrap`.
- Tests: one per business rule, in-memory fakes for ports. Adding a port means adding its fake in the same change.
- yt-dlp is used as a Python library in long-lived worker processes (`ytdlp/worker.py`), started with the app, so that requests do not pay for its loading.
- Streams come from the `visionos` client: Opus, no ad delay. Refusals (403) depend on the yt-dlp session (its cookies), not on the track: about one new session in five has nearly all its URLs refused, the others none. The worker checks each URL with the request the player will make, and changes session on a refusal. Last resort: the `tv_simply` client, lower quality (AAC) but neither refused nor delayed. A track the player still cannot play is retried once with it.
- Dead ends: the default client answers 403 for about 6 s (ad delay), and skipping the web page (`player_skip`) triggers YouTube's bot check.
- Stream URLs are cached, and those of the search results and of the next track are resolved ahead. The radio loads in the background. A track that cannot be played is skipped, three failures in a row stop the queue (`FailureStreak`).
- Without a JavaScript runtime (a phone) the `tv_simply` fallback cannot run: the worker then renews its session and retries `visionos`.
- yt-dlp breaks when YouTube changes: keep every detail of it inside its adapter, and keep it up to date (`python -m pip install -U -r requirements.txt`).

## Android
- The Rust core runs unchanged. Two adapters live in `apps/orpheus/src/platform/android.rs` and call one Kotlin plugin, `OrpheusPlugin`: `YtDlpBridge` (yt-dlp on the embedded Python, Chaquopy) and `ExoAudioPlayer` (ExoPlayer).
- The same `worker.py` serves both platforms: worker processes on the PC, a thread pool in the app.
- Embedded Python exists for 64-bit only: the APK is built for arm64-v8a and x86_64.
- Back sends the app to the background: closing the activity would end the process and the music.
- `PlaybackService` (Media3) keeps the app in the foreground and shows the notification and lock screen controls. Play and pause act on the player; next and previous are sent back to Rust, which holds the queue.
- Between two tracks the player keeps the previous one, paused, so that the notification stays.
- Swiping the app away from the recent apps ends the music.

## Errors

An error is returned to whoever can act on it. One that stops there is logged, through the
`log` facade in Application and Infrastructure: the Domain only returns. The app writes the
log to a file and to the system output, and every failure told to the page is in it.
