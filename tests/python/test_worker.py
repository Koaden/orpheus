import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[2] / "core/infrastructure/src/ytdlp"))

import worker  # noqa: E402


class YouTube:
    """Refuses the fast streams of its first sessions."""

    def __init__(self, refused_sessions):
        self.refused_sessions = refused_sessions
        self.session = 0

    def extract(self, url, **options):
        if options == worker.RELIABLE_STREAM:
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


if __name__ == "__main__":
    unittest.main()
