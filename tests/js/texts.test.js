import assert from "node:assert/strict";
import { test } from "node:test";
import "./browser.js";

const { duration } = await import("../../apps/orpheus/ui/js/dom.js");
const { lengthOf, sizeOf } = await import("../../apps/orpheus/ui/js/playlists.js");

test("a track lasts minutes and two figures of seconds", () => {
  assert.equal(duration(65), "1:05");
});

test("an unknown duration says nothing", () => {
  assert.equal(duration(null), "");
});

test("one song is not counted in the plural", () => {
  assert.equal(sizeOf(1), "1 song");
  assert.equal(sizeOf(2), "2 songs");
});

test("a long playlist is told in hours", () => {
  assert.equal(lengthOf(59 * 60), "59 min");
  assert.equal(lengthOf(61 * 60), "1 h 1 min");
});
