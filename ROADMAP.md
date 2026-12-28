# Roadmap

Milestones in order, without dates. Their scope is described in [product](docs/product.md).

| # | Milestone | State |
|---|---|---|
| M1 | Search and play | done |
| M2 | Desktop and Android apps | done, experimental |
| M3 | Front-end foundations | next |
| M4 | Library | planned |
| M5 | Lyrics | planned |
| M6 | Languages | planned |
| M7 | Sync between devices | later |
| M8 | Statistics | later |
| M9 | Playlist import | later |
| M10 | iOS | later, no commitment |

## M1: Search and play

- [x] Search in YouTube Music's ranking
- [x] Stream without downloading, through yt-dlp
- [x] Play, pause, stop, next, previous
- [x] Play queue: add a track, play the results from a track
- [x] Shuffle and repeat one
- [x] End of queue setting: radio, stop or repeat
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

- [ ] Navigation
- [ ] Design tokens: dark theme, periwinkle accent, typography, spacing
- [ ] Shared components: track row, player bar, buttons
- [ ] Existing screens rebuilt on these foundations
- [ ] Interface in English by default, all texts in one place
- [ ] Track row menu, swipe to add to the queue on mobile
- [ ] Android: check the end of a track with the screen off, unplugged
- [ ] Android: check the lock screen controls
- [ ] Android: check that Stop removes the notification

## M4: Library

- [ ] SQLite storage and event log
- [ ] Listening history
- [ ] Volume kept between launches
- [ ] Personal playlists
- [ ] Liked songs, a default playlist filled by a quick add button
- [ ] Downloads, a downloaded track is always played locally
- [ ] Artist pages and albums

## M5: Lyrics

- [ ] Lyrics of the current track
- [ ] Synchronised lyrics when available

## M6: Languages

- [ ] Language choice: English and French
- [ ] French translation

## M7: Sync between devices

- [ ] Device pairing
- [ ] Event exchange over the local network

## M8: Statistics

- [ ] Listening statistics
- [ ] Yearly recap

## M9: Playlist import

- [ ] Import from Spotify exports
- [ ] Import from Deezer exports

## M10: iOS

- [ ] iOS app
