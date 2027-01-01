# Product

## Need
A personal music player that owns its library and history, on every device, without an account. Each user runs their own copy.

## Scope
The target, not what exists today: see the [roadmap](../ROADMAP.md).

- One search, in YouTube Music's ranking: songs and videos, the latter for what has no song (live versions, audiobooks).
- Stream without downloading by default.
- Artist pages and albums.
- Lyrics, synchronised when available.
- Download a track for offline use. A downloaded track is always played locally.
- Personal playlists.
- Discovery: a radio built from what was started (YouTube mixes of several tracks, or of the album), shaped on the device by what is liked and skipped, and made of the downloads offline.
- Suggestions: mixes around the artists listened to most and around the genres they are found in, and albums of theirs not heard yet. A mix can be kept as a playlist, which keeps its cover and is removed from the mix page. See [when suggestions change](#when-suggestions-change).
- Listening history, for statistics and a yearly recap.
- Playlists that fill themselves from the history: what is on repeat, what is worth hearing again.
- Podcasts and audiobooks, resumed where they stopped, kept apart from music in suggestions and statistics.
- Several devices (PC, phone) kept in sync over the local network, automatically, eventually consistent.
- Playlist import from Spotify and Deezer exports.

## When suggestions change
Home shows two things: **which** mixes and albums are offered, and, for a mix, **what is inside** it. Each changes on its own, and nothing changes at a set time: it is checked when Home or a mix is opened.

| What | Example | Changes when |
|---|---|---|
| Which artist mixes are offered | "Mix Queen", "Mix Air" | the artists listened to most change |
| Which genre mixes are offered | a hard rock mix | 7 days have passed, or the 5 artists listened to most change |
| The tracks inside a mix | what "Mix Queen" plays | the mix is opened more than 24 hours after its tracks were fetched |
| Which albums are offered | an album by Queen not heard yet | 7 days have passed, or the artists listened to most change |

- An album that is played or saved leaves the list, and the next one takes its place at once.
- Tracks that are skipped leave a mix, and liked ones move up, each time it is opened.
- A mix kept as a playlist is a copy: it no longer changes by itself.
- A new list can look like the old one, as it comes from the same artists.

## Platforms
Windows and Android first, then Linux. iOS last, with no commitment.

## Out of scope
- Hosting, relaying or sharing audio.
- Accounts and any server.
- Social features, recommendations built from other listeners.
