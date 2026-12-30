import assert from "node:assert/strict";
import { test } from "node:test";
import { asked } from "./browser.js";

const { creditsOf } = await import("../../apps/orpheus/ui/js/credits.js");
const { artistPageOf } = await import("../../apps/orpheus/ui/js/artist-pages.js");

test("several credits are named one by one", () => {
  const credits = [{ name: "A" }, { name: "B" }];

  assert.deepEqual(creditsOf({ artist: "A, B", credits }), credits);
});

test("a lone artist keeps the name the source gave", () => {
  const track = { artist: "A", artist_id: "1", credits: [] };

  assert.deepEqual(creditsOf(track), [{ name: "A", artist_id: "1" }]);
});

test("the artist of a song has a page", () => {
  const song = { artist_id: "singer", cover: "https://lh3.googleusercontent.com/art" };

  assert.equal(artistPageOf(song), "singer");
});

test("who put a video online is asked about once", async () => {
  const video = { artist_id: "channel", cover: "https://i.ytimg.com/vi/x/hq.jpg" };

  assert.equal(artistPageOf(video), null);
  assert.equal(artistPageOf(video), null);
  await new Promise(setImmediate);

  const questions = asked.filter(([command]) => command === "has_artist_page");
  assert.deepEqual(questions, [["has_artist_page", { id: "channel" }]]);
});
