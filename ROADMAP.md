# Roadmap

Milestones in order, without dates. Their scope is described in [product](docs/product.md).

| # | Milestone | State |
|---|---|---|
| M1 | Search and play | done |
| M2 | Desktop and Android apps | done, experimental |
| M3 | Front-end foundations | done |
| M4 | Library | done |
| M5 | Lyrics | done |
| M6 | Settings | planned |
| M7 | Sync between devices | later |
| M8 | Statistics | later |
| M9 | Playlist import | later |
| M10 | Multiplatform | later |
| M11 | Releases | later |

## M1: Search and play

- [x] Search in YouTube Music's ranking
- [x] Stream without downloading, through yt-dlp
- [x] Play, pause, stop, next, previous
- [x] Play queue: add a track
- [x] Shuffle and repeat one
- [x] End of queue setting: radio, stop or repeat, replaced in M3
- [x] Radio from a track
- [x] Stream addresses resolved ahead of time
- [x] Unplayable tracks skipped, playback stops after three failures in a row

## M2: Desktop and Android apps

- [x] Tauri app on Windows
- [x] Tauri app on Android, with yt-dlp embedded
- [x] Seek within a track
- [x] Volume on desktop
- [x] Android: playback in the background
- [x] Android: media notification with play, pause, next and previous

## M3: Front-end foundations

- [x] Navigation
- [x] Design tokens: dark theme, periwinkle accent, typography, spacing
- [x] Shared components: track row, player bar, buttons
- [x] Existing screens rebuilt on these foundations
- [x] Interface in English by default, all texts in one place
- [x] Track row menu, swipe to add to the queue on mobile
- [x] Queue in two parts: tracks added by hand play before the rest of what was started
- [x] Repeat button with three states (off, all, one), replacing the end of queue setting
- [x] Radio by itself when nothing is left to play and repeat is off

## M4: Library

- [x] SQLite storage and event log
- [x] Listening history
- [x] Volume kept between launches
- [x] Personal playlists, renamed, reordered and given a cover
- [x] Liked songs, a default playlist filled by a quick add button
- [x] Downloads, a downloaded track is always played locally
- [x] A playlist or an album kept on the device, with what is added to it
- [x] Offline, what is on the device plays
- [x] Artist pages and albums, reached from any track
- [x] Queue reordered, emptied of a track or skipped ahead
- [x] Last track resumed where it stopped
- [x] Covers, and a player tinted with them
- [x] Desktop layout
- [x] Radio from several tracks or the album, shaped by likes and skips, and from the downloads offline
- [x] Home: mixes around the most listened artists and their genres, albums to discover

## M5: Lyrics

- [x] Lyrics of the current track
- [x] Synchronised lyrics when available

## M6: Settings

- [x] Settings page
- [x] Language choice: English and French
- [x] French translation
- [x] Storage: space used by downloads, remove them all
- [x] About: version, license, source code

## M7: Sync between devices

- [ ] Device pairing
- [ ] Event exchange over the local network

## M8: Statistics

- [ ] Listening statistics
- [ ] Yearly recap

## M9: Playlist import

- [ ] Import from Spotify exports
- [ ] Import from Deezer exports

## M10: Multiplatform

- [ ] Linux app
- [ ] iOS app, with no commitment

## M11: Releases

- [ ] Versioned releases published on the repository
- [ ] Windows executable
- [ ] Linux executable
- [ ] Android APK
