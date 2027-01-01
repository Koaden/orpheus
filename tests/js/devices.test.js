import assert from "node:assert/strict";
import { test } from "node:test";
import "./browser.js";

const { statusOf, syncedAgo } = await import("../../apps/orpheus/ui/js/devices.js");

test("a device never synced says so", () => {
  assert.equal(syncedAgo(null, 1000), "Never synced");
});

test("a sync under a minute old is just now", () => {
  assert.equal(syncedAgo(1000, 1059), "Synced just now");
});

test("an older sync is told in the largest unit it fills", () => {
  assert.equal(syncedAgo(0, 5 * 60), "Synced 5 minutes ago");
  assert.equal(syncedAgo(0, 2 * 3600), "Synced 2 hours ago");
  assert.equal(syncedAgo(0, 3 * 86400), "Synced 3 days ago");
});

test("a device is told reachable or not, then its last sync", () => {
  assert.equal(statusOf(true, 1000, 1059), "Available · synced just now");
  assert.equal(statusOf(false, null, 1000), "Out of reach · never synced");
});
