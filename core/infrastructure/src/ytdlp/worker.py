"""Long-lived yt-dlp process: one JSON request per line on stdin, one JSON answer per line."""

import contextlib
import json
import os
import re
import sys
import threading
import urllib.error
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor

import yt_dlp
import ytmusicapi


def stream_options(client):
    return {"format": "bestaudio/best", "extractor_args": {"youtube": {"player_client": [client]}}}


# Opus, but YouTube refuses nearly every URL of about one session in five.
FAST_STREAM = stream_options("visionos")
FAST_ATTEMPTS = 3
# AAC, never seen refused.
RELIABLE_STREAM = stream_options("tv_simply")
PLAYABLE_RESULTS = ("song", "video")
SEARCHED_KINDS = ("songs", "videos", "artists", "albums")
FOUND_ARTISTS = 3
FOUND_ALBUMS = 4
POPULAR_TRACKS = 5
# The size asked for is written in the address of YouTube Music's pictures.
PICTURE_SIZE = re.compile(r"=w\d+-h\d+")
COVER_SIZE = "=w544-h544"
# A genre has some hundred playlists: the first tell which genres are worth reading further.
SAMPLED_PLAYLISTS = 8
DEEP_GENRES = 3
DEEP_PLAYLISTS = 40
GENRE_TRACKS = 100
GENRE_THREADS = 8
LRCLIB = "https://lrclib.net/api"
# The lengths LRCLIB accepts.
LRCLIB_SECONDS = range(1, 3601)

# A YoutubeDL serves one thread at a time: Android calls this module from several.
_local = threading.local()
_music = ytmusicapi.YTMusic()
# Asking for timed lyrics switches a client to the mobile app while it lasts, which its
# other requests must not see: lyrics have their own, asked one at a time.
_lyrics_music = ytmusicapi.YTMusic()
_lyrics_lock = threading.Lock()


def session_key(options):
    return json.dumps(options, sort_keys=True)


def extract(url, download=False, **options):
    key = session_key(options)
    downloaders = thread_downloaders()
    if key not in downloaders:
        downloaders[key] = yt_dlp.YoutubeDL(
            {
                "quiet": True,
                "no_warnings": True,
                "noprogress": True,
                "noplaylist": True,
                **options,
            }
        )
    return downloaders[key].extract_info(url, download=download)


def thread_downloaders():
    if not hasattr(_local, "downloaders"):
        _local.downloaders = {}
    return _local.downloaders


def renew_session(**options):
    """The next extraction starts with new cookies, hence as another visitor for YouTube."""
    thread_downloaders().pop(session_key(options), None)


def is_playable(stream_url):
    request = urllib.request.Request(stream_url, headers={"Range": "bytes=0-"})
    try:
        with urllib.request.urlopen(request, timeout=5):
            return True
    except OSError:
        return False


def watch_url(video_id):
    return f"https://www.youtube.com/watch?v={video_id}"


def results_or_none(lookup):
    """Durations are a detail: a search does not fail for lack of them."""
    try:
        return lookup.result()
    except Exception:
        return []


def cover_url(thumbnails):
    """The square art of a result, or None for a video, which only has a frame."""
    for thumbnail in reversed(thumbnails or []):
        url, sized = PICTURE_SIZE.subn(COVER_SIZE, thumbnail["url"])
        if sized:
            return url
    return None


def artist_names(result):
    return ", ".join(artist["name"] for artist in result.get("artists") or [])


def first_artist_id(result):
    # Who uploads a video is mostly a mere channel, which has no page of an artist.
    if result.get("videoType") == "MUSIC_VIDEO_TYPE_UGC":
        return None
    return next((a["id"] for a in result.get("artists") or [] if a.get("id")), None)


def credits(result):
    linked = result.get("videoType") != "MUSIC_VIDEO_TYPE_UGC"
    return [
        {"name": artist["name"], "artist_id": artist.get("id") if linked else None}
        for artist in result.get("artists") or []
    ]


def track_entry(result, cover=None, album=None):
    listed = result.get("album")
    return {
        "id": result["videoId"],
        "title": result["title"],
        "channel": artist_names(result),
        "artist_id": first_artist_id(result),
        "credits": credits(result),
        "album": album or (listed.get("id") if isinstance(listed, dict) else None),
        "duration": result.get("duration_seconds"),
        "cover": cover or cover_url(result.get("thumbnails")),
    }


def album_entry(result, artist, kind):
    return {
        "id": result["browseId"],
        "title": result["title"],
        "artist": artist,
        "kind": result.get("type") or kind,
        "year": result.get("year"),
        "cover": cover_url(result.get("thumbnails")),
    }


def clock_seconds(length):
    """The seconds of a length written "4:05" or "1:02:03"."""
    if not length:
        return None
    seconds = 0
    for part in length.split(":"):
        seconds = seconds * 60 + int(part)
    return seconds


def radio(video_id, limit, catalog=_music):
    """What YouTube Music plays after a track, each with its artists."""
    mix = catalog.get_watch_playlist(video_id, playlistId=f"RD{video_id}", limit=limit)
    return mix_entries(mix, limit)


def album_radio(album_id, limit, catalog=_music):
    """What YouTube Music plays after a whole album."""
    playlist_id = catalog.get_album(album_id).get("audioPlaylistId")
    if not playlist_id:
        return {"entries": []}
    mix = catalog.get_watch_playlist(playlistId=f"RDAMPL{playlist_id}", limit=limit)
    return mix_entries(mix, limit)


def mix_entries(mix, limit):
    entries = [
        track_entry(
            {
                **track,
                "thumbnails": track.get("thumbnail"),
                "duration_seconds": clock_seconds(track.get("length")),
            }
        )
        for track in mix["tracks"]
        if track.get("videoId") and track.get("title")
    ]
    return {"entries": entries[:limit]}


def genre_playlists(artists, catalog=_music):
    """The playlists of the genres in which some of these artists are."""
    wanted = {name.lower() for name in artists}
    genres = catalog.get_mood_categories()["Genres"]

    failures = []

    def found_in(playlist):
        try:
            tracks = catalog.get_playlist(playlist["playlistId"], limit=GENRE_TRACKS)["tracks"]
        except Exception as error:
            failures.append(error)
            return None
        names = {t["artists"][0]["name"].lower() for t in tracks if t.get("artists")}
        return {
            "id": playlist["playlistId"],
            "title": playlist["title"],
            "artists": sorted(names & wanted),
        }

    def listed(genre):
        try:
            return catalog.get_mood_playlists(genre["params"])
        except Exception as error:
            failures.append(error)
            return []

    with ThreadPoolExecutor(GENRE_THREADS) as pool:
        playlists = list(pool.map(listed, genres))
        sampled = [list(pool.map(found_in, some[:SAMPLED_PLAYLISTS])) for some in playlists]
        hits = [sum(len(p["artists"]) for p in some if p) for some in sampled]
        best = sorted(range(len(genres)), key=lambda i: -hits[i])[:DEEP_GENRES]
        deeper = [
            p for i in best if hits[i] for p in playlists[i][SAMPLED_PLAYLISTS:DEEP_PLAYLISTS]
        ]
        found = [p for some in sampled for p in some] + list(pool.map(found_in, deeper))
    kept = [p for p in found if p and p["artists"]]
    # Nothing found because calls failed is not an answer to keep.
    if failures and not kept:
        raise failures[0]
    return {"playlists": kept}


def genre_tracks(playlist_id, catalog=_music):
    tracks = catalog.get_playlist(playlist_id, limit=GENRE_TRACKS)["tracks"]
    return {
        "entries": [
            track_entry(t)
            for t in tracks
            if t.get("videoId") and t.get("title") and t.get("isAvailable", True)
        ]
    }


def search(query, limit, find=_music.search):
    """The results in YouTube Music's own order, the playlists left out."""
    # The unfiltered results mostly come without their details, the filtered ones have them.
    with ThreadPoolExecutor() as pool:
        lookups = {kind: pool.submit(find, query, filter=kind) for kind in SEARCHED_KINDS}
        ranked = find(query, filter=None)
    filtered = {kind: results_or_none(lookup) for kind, lookup in lookups.items()}
    details = {}
    for result in (*filtered["songs"], *filtered["videos"]):
        details.setdefault(result.get("videoId"), result)
    entries = {}
    for result in ranked:
        video_id = result.get("videoId")
        if result["resultType"] in PLAYABLE_RESULTS and video_id:
            known = {key: value for key, value in result.items() if value}
            entries[video_id] = track_entry({**details.get(video_id, {}), **known})
    artists = [
        {"id": r["browseId"], "name": r["artist"], "cover": cover_url(r.get("thumbnails"))}
        for r in filtered["artists"]
        if r.get("browseId")
    ]
    albums = [
        album_entry(r, artist_names(r), "Album") for r in filtered["albums"] if r.get("browseId")
    ]
    return {
        "entries": list(entries.values())[:limit],
        "artists": artists[:FOUND_ARTISTS],
        "albums": albums[:FOUND_ALBUMS],
    }


def artist(artist_id, catalog=_music):
    try:
        page = catalog.get_artist(artist_id)
    except KeyError:
        # What a channel without the page of an artist answers.
        return {"found": False}
    songs = page.get("songs") or {}
    popular = songs.get("results") or []
    if songs.get("browseId"):
        # Their playlist tells the durations, which the artist page does not.
        with contextlib.suppress(Exception):
            popular = catalog.get_playlist(songs["browseId"], limit=POPULAR_TRACKS)["tracks"]
    return {
        "name": page["name"],
        "cover": cover_url(page.get("thumbnails")),
        "album_count": album_count(page, catalog),
        "entries": [track_entry(t) for t in popular if t.get("videoId")][:POPULAR_TRACKS],
        "albums": [
            album_entry(result, page["name"], kind)
            for section, kind in (("albums", "Album"), ("singles", "Single"))
            for result in (page.get(section) or {}).get("results") or []
        ],
    }


def album_count(page, catalog):
    """The artist page only shows the first albums: the others are asked for."""
    section = page.get("albums") or {}
    if not section.get("params"):
        return len(section.get("results") or [])
    with contextlib.suppress(Exception):
        return len(catalog.get_artist_albums(section["browseId"], section["params"], limit=None))
    return None


def has_artist_page(artist_id, catalog=_music):
    try:
        catalog.get_artist(artist_id)
    except KeyError:
        return {"found": False}
    return {"found": True}


def album(album_id, catalog=_music):
    page = catalog.get_album(album_id)
    cover = cover_url(page.get("thumbnails"))
    return {
        "title": page["title"],
        "artist": artist_names(page),
        "artist_id": first_artist_id(page),
        "kind": page.get("type") or "Album",
        "year": page.get("year"),
        "cover": cover,
        "entries": [
            track_entry(t, cover=cover, album=album_id)
            for t in page.get("tracks") or []
            if t.get("videoId") and t.get("isAvailable", True)
        ],
    }


def resolve(
    video_id, reliable=False, extract=extract, renew_session=renew_session, is_playable=is_playable
):
    url = watch_url(video_id)
    for _ in range(0 if reliable else FAST_ATTEMPTS):
        try:
            info = extract(url, **FAST_STREAM)
        except yt_dlp.utils.DownloadError:
            break
        if is_playable(info["url"]):
            return {"url": info["url"]}
        renew_session(**FAST_STREAM)
    try:
        return {"url": extract(url, **RELIABLE_STREAM)["url"]}
    except yt_dlp.utils.DownloadError:
        # It needs a JavaScript runtime, which a phone lacks: new visitors on the fast one.
        for _ in range(FAST_ATTEMPTS):
            renew_session(**FAST_STREAM)
            stream_url = extract(url, **FAST_STREAM)["url"]
            if is_playable(stream_url):
                break
        return {"url": stream_url}


def download(video_id, folder, extract=extract, renew_session=renew_session):
    """Saves the audio in the folder.

    The fast client comes first here: it offers the audio alone, where the reliable one
    only has it along with the picture.
    """
    url = watch_url(video_id)
    into = {"outtmpl": os.path.join(folder, "%(id)s.%(ext)s")}
    for attempt in range(FAST_ATTEMPTS):
        if attempt:
            renew_session(**FAST_STREAM, **into)
        try:
            return saved(extract(url, download=True, **FAST_STREAM, **into))
        except yt_dlp.utils.DownloadError:
            pass
    return saved(extract(url, download=True, **RELIABLE_STREAM, **into))


def saved(info):
    return {"file": info["requested_downloads"][0]["filepath"]}


def ask_lrclib(path, params, agent):
    """The parsed answer, or None when LRCLIB has nothing."""
    url = f"{LRCLIB}/{path}?{urllib.parse.urlencode(params)}"
    request = urllib.request.Request(url, headers={"User-Agent": agent})
    try:
        with urllib.request.urlopen(request, timeout=10) as response:
            return json.load(response)
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return None
        raise


def lyrics(songs, seconds, agent, ask=ask_lrclib):
    """The songs of LRCLIB that may be this one, under the first name it knows any by."""
    for song in songs:
        matches = lrclib_matches(song, seconds, agent, ask)
        if matches:
            break
    return {"matches": matches}


def lrclib_matches(song, seconds, agent, ask):
    named = {"track_name": song["title"], "artist_name": song["artist"]}
    matches = []
    if seconds in LRCLIB_SECONDS:
        exact = ask("get", {**named, "duration": seconds}, agent)
        matches = [exact] if exact else []
    # The exact match may only have the words, where another of the same song has the timing.
    if not any(m.get("syncedLyrics") or m.get("instrumental") for m in matches):
        try:
            matches += ask("search", named, agent) or []
        except Exception:
            if not matches:
                raise
    return matches


def video_lyrics(video_id, catalog=_lyrics_music):
    """What YouTube Music shows as the lyrics of a video: most videos have none."""
    with _lyrics_lock:
        browse_id = catalog.get_watch_playlist(video_id).get("lyrics")
        found = catalog.get_lyrics(browse_id, timestamps=True) if browse_id else None
    if not found:
        return {"synced": None, "plain": None}
    if not found["hasTimestamps"]:
        return {"synced": None, "plain": found["lyrics"]}
    # A note stands for a break.
    lines = [[line.start_time, line.text.replace("\u266a", "").strip()] for line in found["lyrics"]]
    return {"synced": lines, "plain": "\n".join(text for _, text in lines)}


def answer(request):
    match request["op"]:
        case "search":
            return search(request["query"], request["limit"])
        case "radio":
            return radio(request["video_id"], request["limit"])
        case "album_radio":
            return album_radio(request["album_id"], request["limit"])
        case "genre_playlists":
            return genre_playlists(request["artists"])
        case "genre_tracks":
            return genre_tracks(request["playlist_id"])
        case "artist":
            return artist(request["artist_id"])
        case "artist_page":
            return has_artist_page(request["artist_id"])
        case "album":
            return album(request["album_id"])
        case "resolve":
            return resolve(request["video_id"], request["reliable"])
        case "download":
            return download(request["video_id"], request["folder"])
        case "lyrics":
            return lyrics(request["songs"], request["seconds"], request["agent"])
        case "video_lyrics":
            return video_lyrics(request["video_id"])


def answer_line(line):
    """One JSON request, one JSON answer."""
    try:
        response = {"ok": answer(json.loads(line))}
    except Exception as error:
        response = {"error": str(error)}
    return json.dumps(response)


def main():
    answers = sys.stdout
    sys.stdout = sys.stderr
    for line in sys.stdin:
        print(answer_line(line), file=answers, flush=True)


if __name__ == "__main__":
    main()
