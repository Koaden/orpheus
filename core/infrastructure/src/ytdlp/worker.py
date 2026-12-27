"""Long-lived yt-dlp process: one JSON request per line on stdin, one JSON answer per line."""

import json
import sys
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
ENTRY_FIELDS = ("id", "title", "channel", "uploader", "duration")
PLAYABLE_RESULTS = ("song", "video")

_downloaders = {}
_music = ytmusicapi.YTMusic()


def session_key(options):
    return json.dumps(options, sort_keys=True)


def extract(url, **options):
    key = session_key(options)
    if key not in _downloaders:
        _downloaders[key] = yt_dlp.YoutubeDL(
            {"quiet": True, "no_warnings": True, "noplaylist": True, **options}
        )
    return _downloaders[key].extract_info(url, download=False)


def renew_session(**options):
    """The next extraction starts with new cookies, hence as another visitor for YouTube."""
    _downloaders.pop(session_key(options), None)


def is_playable(stream_url):
    request = urllib.request.Request(stream_url, headers={"Range": "bytes=0-"})
    try:
        with urllib.request.urlopen(request, timeout=5):
            return True
    except OSError:
        return False


def watch_url(video_id):
    return f"https://www.youtube.com/watch?v={video_id}"


def listing(url, limit):
    info = extract(url, extract_flat="in_playlist", noplaylist=False, playlistend=limit)
    entries = info.get("entries") or []
    return {"entries": [{f: entry.get(f) for f in ENTRY_FIELDS} for entry in entries]}


def results_or_none(lookup):
    """Durations are a detail: a search does not fail for lack of them."""
    try:
        return lookup.result()
    except Exception:
        return []


def search(query, limit, find=_music.search):
    """The results in YouTube Music's own order, albums and artists left out."""
    # The unfiltered results mostly come without their duration, the filtered ones have it.
    with ThreadPoolExecutor() as pool:
        timed = [pool.submit(find, query, filter=kind) for kind in ("songs", "videos")]
        ranked = find(query, filter=None)
    durations = {
        result.get("videoId"): result["duration_seconds"]
        for results in (ranked, *map(results_or_none, timed))
        for result in results
        if result.get("duration_seconds")
    }
    entries = {
        result["videoId"]: {
            "id": result["videoId"],
            "title": result["title"],
            "channel": ", ".join(artist["name"] for artist in result.get("artists") or []),
            "duration": durations.get(result["videoId"]),
        }
        for result in ranked
        if result["resultType"] in PLAYABLE_RESULTS and result.get("videoId")
    }
    return {"entries": list(entries.values())[:limit]}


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
    return {"url": extract(url, **RELIABLE_STREAM)["url"]}


def answer(request):
    match request["op"]:
        case "search":
            return search(request["query"], request["limit"])
        case "radio":
            video_id = request["video_id"]
            return listing(f"{watch_url(video_id)}&list=RD{video_id}", request["limit"])
        case "resolve":
            return resolve(request["video_id"], request["reliable"])


def main():
    answers = sys.stdout
    sys.stdout = sys.stderr
    for line in sys.stdin:
        try:
            response = {"ok": answer(json.loads(line))}
        except Exception as error:
            response = {"error": str(error)}
        print(json.dumps(response), file=answers, flush=True)


if __name__ == "__main__":
    main()
