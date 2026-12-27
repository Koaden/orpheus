# Product

## Need
Replace a paid music streaming subscription with a small personal app, and learn Rust while building it. Users: me, maybe a few friends, each running their own copy.

## V1: command line
- `search <query>`: list matching tracks (title, artist or channel, duration).
- `play <number>`: stream a result without downloading it.
- A play queue: add, next, previous.

## Later
1. Tauri 2 desktop app: player, playlists, library (SQLite).
2. Mobile. The phone must resolve streams itself or go through a home server: to be decided. Android is far simpler than iOS.

## Out of scope
- Hosting or sharing audio.
- Accounts, social features, recommendations.
