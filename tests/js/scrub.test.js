import assert from "node:assert/strict";
import { test } from "node:test";
import { refuseScrolls } from "../../apps/orpheus/ui/js/scrub.js";

/** A slider a finger lands on, which moves it at once as a browser does. */
function touched() {
  const bar = Object.assign(new EventTarget(), { value: "10" });
  const scrolled = refuseScrolls(bar, (value) => (bar.value = value));
  const send = (type, values) => bar.dispatchEvent(Object.assign(new Event(type), values));
  send("pointerdown", { pointerType: "touch", clientX: 0, clientY: 0 });
  bar.value = "80";
  send("input");
  return { bar, scrolled, send };
}

test("a finger going down leaves the slider where it was", () => {
  const { bar, scrolled, send } = touched();
  send("pointermove", { clientX: 2, clientY: 20 });
  assert.equal(bar.value, "10");
  assert.equal(scrolled(), true);
});

test("a touch the page takes to scroll leaves the slider where it was", () => {
  const { bar, send } = touched();
  send("pointercancel");
  assert.equal(bar.value, "10");
});

test("a finger going across keeps moving it, however it drifts after", () => {
  const { bar, scrolled, send } = touched();
  send("pointermove", { clientX: 20, clientY: 2 });
  send("pointermove", { clientX: 25, clientY: 60 });
  assert.equal(bar.value, "80");
  assert.equal(scrolled(), false);
});

test("a tap moves it", () => {
  const { bar, scrolled, send } = touched();
  send("pointerup");
  assert.equal(bar.value, "80");
  assert.equal(scrolled(), false);
});
