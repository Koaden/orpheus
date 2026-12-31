import assert from "node:assert/strict";
import { test } from "node:test";

const { isBrowserShortcut, keepsItsMenu } = await import(
  "../../apps/orpheus/ui/js/browser-defaults.js"
);

test("the shortcuts of a browser are dropped", () => {
  assert.ok(isBrowserShortcut({ key: "p", ctrlKey: true }));
  assert.ok(isBrowserShortcut({ key: "S", metaKey: true }));
  assert.ok(isBrowserShortcut({ key: "F5" }));
});

test("typing and editing keys are left alone", () => {
  assert.ok(!isBrowserShortcut({ key: "p" }));
  assert.ok(!isBrowserShortcut({ key: "v", ctrlKey: true }));
  assert.ok(!isBrowserShortcut({ key: "s", ctrlKey: true, altKey: true }));
});

test("only a text field keeps its context menu", () => {
  assert.ok(keepsItsMenu({ matches: () => true }));
  assert.ok(!keepsItsMenu({ matches: () => false }));
  assert.ok(!keepsItsMenu({}));
});
