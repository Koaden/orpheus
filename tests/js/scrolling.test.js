import assert from "node:assert/strict";
import { test } from "node:test";
import "./browser.js";

const { sidesLeft, stretched } = await import("../../apps/orpheus/ui/js/scrolling.js");

test("what fits has nowhere to go", () => {
  assert.deepEqual(sidesLeft(0, 300, 300), { before: false, after: false });
});

test("what overflows has more on the sides not reached yet", () => {
  assert.deepEqual(sidesLeft(0, 300, 900), { before: false, after: true });
  assert.deepEqual(sidesLeft(200, 300, 900), { before: true, after: true });
  assert.deepEqual(sidesLeft(600, 300, 900), { before: true, after: false });
});

test("a fraction of a pixel short of an end is that end", () => {
  assert.deepEqual(sidesLeft(599.5, 300, 900), { before: true, after: false });
});

test("pushing past an end gives less and less, up to a limit", () => {
  const first = stretched(0, 50);
  const second = stretched(first, 50) - first;
  assert.ok(second > 0 && second < first);
  assert.equal(stretched(0, 1000), 48);
  assert.equal(stretched(0, -1000), -48);
});
