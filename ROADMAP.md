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
| M11 | Releases | later |

## M1: Search and play

- [x] Search in YouTube Music's ranking
- [x] Stream without downloading, through yt-dlp
- [x] Play, pause, stop, next, previous
- [x] Play queue: add a track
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

- [x] Navigation
- [x] Design tokens: dark theme, periwinkle accent, typography, spacing
- [x] Shared components: track row, player bar, buttons
- [x] Existing screens rebuilt on these foundations
- [x] Interface in English by default, all texts in one place
- [x] Track row menu, swipe to add to the queue on mobile
- [ ] Queue in two parts: tracks added by hand play before the rest of what was started
- [ ] Repeat button with three states (off, all, one), replacing the end of queue setting
- [ ] Radio by itself when nothing is left to play and repeat is off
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

## M11: Releases

- [ ] Versioned releases published on the repository
- [ ] Windows executable
- [ ] Linux executable
- [ ] Android APK
