"""Long-lived yt-dlp process: one JSON request per line on stdin, one JSON answer per line."""

import json
import os
import re
import sys
import threading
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
# The size asked for is written in the address of YouTube Music's pictures.
PICTURE_SIZE = re.compile(r"=w\d+-h\d+")
COVER_SIZE = "=w544-h544"

# A YoutubeDL serves one thread at a time: Android calls this module from several.
_local = threading.local()
_music = ytmusicapi.YTMusic()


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


def cover_url(thumbnails):
    """The square art of a result, or None for a video, which only has a frame."""
    for thumbnail in reversed(thumbnails or []):
        url, sized = PICTURE_SIZE.subn(COVER_SIZE, thumbnail["url"])
        if sized:
            return url
    return None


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
            "cover": cover_url(result.get("thumbnails")),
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


def answer(request):
    match request["op"]:
        case "search":
            return search(request["query"], request["limit"])
        case "radio":
            video_id = request["video_id"]
            return listing(f"{watch_url(video_id)}&list=RD{video_id}", request["limit"])
        case "resolve":
            return resolve(request["video_id"], request["reliable"])
        case "download":
            return download(request["video_id"], request["folder"])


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
