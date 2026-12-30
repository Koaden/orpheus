import os
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[2] / "core/infrastructure/src/ytdlp"))

import worker  # noqa: E402
import yt_dlp  # noqa: E402


class YouTube:
    """Refuses the fast streams of its first sessions."""

    def __init__(self, refused_sessions, has_javascript=True):
        self.refused_sessions = refused_sessions
        self.has_javascript = has_javascript
        self.session = 0

    def extract(self, url, **options):
        if options == worker.RELIABLE_STREAM:
            if not self.has_javascript:
                raise yt_dlp.utils.DownloadError("no JavaScript runtime")
            return {"url": "reliable"}
        return {"url": f"fast from session {self.session}"}

    def renew_session(self, **options):
        self.session += 1

    def is_playable(self, url):
        return self.session >= self.refused_sessions

    def resolve(self, **need):
        return worker.resolve(
            "abc",
            extract=self.extract,
            renew_session=self.renew_session,
            is_playable=self.is_playable,
            **need,
        )


class ResolveTest(unittest.TestCase):
    def test_changes_session_when_youtube_refuses_its_streams(self):
        self.assertEqual({"url": "fast from session 1"}, YouTube(refused_sessions=1).resolve())

    def test_falls_back_to_the_reliable_stream(self):
        self.assertEqual({"url": "reliable"}, YouTube(refused_sessions=99).resolve())

    def test_goes_straight_to_the_reliable_stream_on_request(self):
        self.assertEqual({"url": "reliable"}, YouTube(refused_sessions=0).resolve(reliable=True))

    def test_renews_the_fast_stream_where_the_reliable_one_cannot_run(self):
        youtube = YouTube(refused_sessions=0, has_javascript=False)

        self.assertEqual({"url": "fast from session 1"}, youtube.resolve(reliable=True))

    def test_checks_the_streams_that_replace_the_reliable_one(self):
        youtube = YouTube(refused_sessions=2, has_javascript=False)

        self.assertEqual({"url": "fast from session 2"}, youtube.resolve(reliable=True))


class DownloadTest(unittest.TestCase):
    def download(self, refusals):
        asked = []

        def extract(url, download, **options):
            asked.append(options)
            if len(asked) <= refusals:
                raise yt_dlp.utils.DownloadError("refused")
            return {"requested_downloads": [{"filepath": options["outtmpl"]}]}

        answer = worker.download("abc", "music", extract=extract, renew_session=lambda **_: None)
        return answer["file"], asked[-1]

    def test_names_the_file_after_the_video(self):
        file, _ = self.download(refusals=0)

        self.assertEqual(os.path.join("music", "%(id)s.%(ext)s"), file)

    def test_falls_back_to_the_reliable_client(self):
        _, options = self.download(refusals=worker.FAST_ATTEMPTS)

        for name, value in worker.RELIABLE_STREAM.items():
            self.assertEqual(value, options[name])


def result(kind, video_id, **details):
    return {"resultType": kind, "videoId": video_id, "title": "Title", **details}


class SearchTest(unittest.TestCase):
    def search(self, ranked, limit=10, songs=()):
        def find(query, filter):
            if filter == "videos":
                raise OSError("unreachable")
            return list(songs) if filter == "songs" else ranked

        return worker.search("query", limit, find=find)["entries"]

    def test_keeps_the_order_of_the_results_that_can_be_played(self):
        ranked = [result("video", "live"), result("artist", None), result("song", "studio")]

        self.assertEqual(["live", "studio"], [e["id"] for e in self.search(ranked)])

    def test_lists_a_result_once(self):
        ranked = [result("song", "a"), result("song", "a")]

        self.assertEqual(1, len(self.search(ranked)))

    def test_stops_at_the_limit(self):
        ranked = [result("song", "a"), result("song", "b")]

        self.assertEqual(1, len(self.search(ranked, limit=1)))

    def test_names_every_artist(self):
        ranked = [result("song", "a", artists=[{"name": "Mika"}, {"name": "Guest"}])]

        self.assertEqual("Mika, Guest", self.search(ranked)[0]["channel"])

    def test_takes_the_missing_durations_from_the_filtered_searches_that_answer(self):
        songs = [result("song", "a", duration_seconds=187)]

        entries = self.search([result("song", "a")], songs=songs)

        self.assertEqual(187, entries[0]["duration"])

    def test_asks_for_a_large_square_art(self):
        thumbnails = [
            {"url": "https://host/art=w60-h60-l90-rj"},
            {"url": "https://host/art=w120-h120-l90-rj"},
        ]
        ranked = [result("song", "a", thumbnails=thumbnails)]

        self.assertEqual("https://host/art=w544-h544-l90-rj", self.search(ranked)[0]["cover"])

    def test_has_no_art_for_a_video(self):
        ranked = [result("video", "a", thumbnails=[{"url": "https://host/a/hqdefault.jpg"}])]

        self.assertIsNone(self.search(ranked)[0]["cover"])

    def test_lists_the_artists_and_albums_apart(self):
        found = {
            "artists": [{"browseId": "artist", "artist": "Band"}],
            "albums": [{"browseId": "album", "title": "Moments", "artists": [{"name": "Band"}]}],
        }

        answer = worker.search("query", 10, find=lambda query, filter: found.get(filter, []))

        self.assertEqual(["Band"], [artist["name"] for artist in answer["artists"]])
        self.assertEqual(
            [("Moments", "Band")], [(a["title"], a["artist"]) for a in answer["albums"]]
        )


class Catalog:
    def __init__(self, has_playlist=True):
        self.has_playlist = has_playlist

    def get_artist(self, artist_id):
        return {
            "name": "Band",
            "songs": {"browseId": "popular", "results": [result("song", "listed")]},
            "singles": {"results": [{"browseId": "single", "title": "One"}]},
        }

    def get_playlist(self, playlist_id, limit):
        if not self.has_playlist:
            raise OSError("unreachable")
        return {"tracks": [result("song", "timed", duration_seconds=187)]}

    def get_album(self, album_id):
        return {
            "title": "Moments",
            "artists": [{"id": "artist", "name": "Band"}],
            "tracks": [result("song", "a"), result("song", "gone", isAvailable=False)],
        }


class ArtistLinkTest(unittest.TestCase):
    def test_leads_to_no_artist_from_the_video_of_a_channel(self):
        video = result("video", "a", videoType="MUSIC_VIDEO_TYPE_UGC")

        self.assertIsNone(worker.track_entry(video)["artist_id"])

    def test_names_each_artist_of_a_track(self):
        song = {
            "videoId": "v",
            "title": "t",
            "artists": [{"name": "Mika", "id": "a"}, {"name": "Guest", "id": None}],
        }

        self.assertEqual(
            [{"name": "Mika", "artist_id": "a"}, {"name": "Guest", "artist_id": None}],
            worker.track_entry(song)["credits"],
        )

    def test_counts_the_albums_the_artist_page_leaves_out(self):
        class Prolific(Catalog):
            def get_artist(self, artist_id):
                albums = {"browseId": "all", "params": "more", "results": [{}]}
                return {"name": "Band", "albums": albums}

            def get_artist_albums(self, browse_id, params, limit):
                return [{}] * 12

        self.assertEqual(12, worker.album_count(Prolific().get_artist("artist"), Prolific()))

    def test_does_not_count_albums_it_cannot_all_see(self):
        page = {"albums": {"browseId": "all", "params": "more", "results": [{}]}}

        self.assertIsNone(worker.album_count(page, Catalog()))

    def test_says_that_a_channel_has_no_artist_page(self):
        class Channel:
            def get_artist(self, artist_id):
                raise KeyError("musicImmersiveHeaderRenderer")

        with self.assertRaisesRegex(LookupError, "no artist page"):
            worker.artist("channel", catalog=Channel())

    def test_tells_whether_a_channel_has_an_artist_page(self):
        class Channel:
            def get_artist(self, artist_id):
                raise KeyError("musicImmersiveHeaderRenderer")

        self.assertEqual({"found": False}, worker.has_artist_page("channel", catalog=Channel()))
        self.assertEqual({"found": True}, worker.has_artist_page("artist", catalog=Catalog()))


class RadioTest(unittest.TestCase):
    class Mix:
        def get_watch_playlist(self, video_id, playlistId, limit):
            queen = {"name": "Queen", "id": "UCqueen"}
            bowie = {"name": "David Bowie", "id": "UCbowie"}
            track = {
                "videoId": "abc",
                "title": "Under Pressure",
                "length": "1:02:03",
                "artists": [queen, bowie],
                "album": {"id": "MPREb_hot", "name": "Hot Space"},
            }
            return {"tracks": [track, {**track, "videoId": "def"}]}

    def test_names_each_artist_of_the_tracks_that_follow(self):
        [first] = worker.radio(video_id="abc", limit=1, catalog=self.Mix())["entries"]

        self.assertEqual("Queen, David Bowie", first["channel"])
        self.assertEqual(["UCqueen", "UCbowie"], [c["artist_id"] for c in first["credits"]])
        self.assertEqual(3723, first["duration"])
        self.assertEqual("MPREb_hot", first["album"])


class PageTest(unittest.TestCase):
    def test_takes_the_popular_tracks_with_their_durations(self):
        page = worker.artist("artist", catalog=Catalog())

        self.assertEqual(187, page["entries"][0]["duration"])
        self.assertEqual([("One", "Single")], [(a["title"], a["kind"]) for a in page["albums"]])

    def test_keeps_the_popular_tracks_without_their_playlist(self):
        page = worker.artist("artist", catalog=Catalog(has_playlist=False))

        self.assertEqual(["listed"], [entry["id"] for entry in page["entries"]])

    def test_lists_the_tracks_of_an_album_that_can_be_played(self):
        page = worker.album("album", catalog=Catalog())

        self.assertEqual([("a", "album")], [(e["id"], e["album"]) for e in page["entries"]])


if __name__ == "__main__":
    unittest.main()
