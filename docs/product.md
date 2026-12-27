# Product

## Need
Replace a paid music streaming subscription with a personal app. Users: me and a few friends, each running their own copy.

## Scope
- One search, in YouTube Music's ranking: songs and videos, the latter for what has no song (live versions, audiobooks).
- Stream without downloading by default.
- Artist pages and albums.
- Lyrics, synchronised when available.
- Download a track for offline use. A downloaded track is always played locally.
- Personal playlists.
- Discovery: a radio built from a track (YouTube mix).
- Listening history, for statistics and a yearly recap.
- Several devices (PC, phone) kept in sync over the local network, automatically, eventually consistent.
- Later: playlist import from Spotify and Deezer exports.

## Platforms
Windows and Android first. iOS last, with no commitment.

## Milestones
| # | Content | Outcome |
|---|---|---|
| M0 | Workspace, docs, CI | done |
| M1 | CLI: search, stream, play queue, shuffle, repeat, radio | listen from the terminal |
| M2 | Android spike: play a stream on a real phone | biggest risk lifted |
| M3 | SQLite library, artists and albums, playlists, downloads, event log | a real library |
| M4 | Tauri desktop app, then lyrics | daily use on PC |
| M5 | Android app, playback with the screen off | daily use on mobile |
| M6 | Wi-Fi sync between paired devices | cancel Spotify |
| M7 | Statistics and recap | |
| M8 | Spotify and Deezer import | |
| M9 | iOS | |

## Out of scope
- Hosting, relaying or sharing audio.
- Accounts and any server.
- Social features, personalised recommendations.
