import assert from "node:assert/strict";
import { test } from "node:test";
import { onSwipeRight } from "../../apps/orpheus/ui/js/swipe.js";

/** A row as the gesture sees it, on a page where nothing is being moved. */
function row() {
  const node = new EventTarget();
  node.style = {};
  node.classList = { add() {}, remove() {}, toggle() {} };
  node.closest = () => null;
  return node;
}

function send(node, type, values) {
  const event = Object.assign(new Event(type), values);
  node.dispatchEvent(event);
}

function swipe(node, distance, pointerType = "touch") {
  send(node, "pointerdown", { pointerType, clientX: 0 });
  send(node, "pointermove", { clientX: distance });
  send(node, "pointerup");
}

function swiped(distance, pointerType) {
  const node = row();
  let done = 0;
  onSwipeRight(node, () => done++);
  swipe(node, distance, pointerType);
  return done;
}

test("a row swiped far enough runs its action", () => {
  assert.equal(swiped(100), 1);
});

test("a short swipe runs nothing", () => {
  assert.equal(swiped(40), 0);
});

test("a mouse does not swipe", () => {
  assert.equal(swiped(100, "mouse"), 0);
});

test("the click that ends a swipe does not play the track", () => {
  const node = row();
  let played = 0;
  onSwipeRight(node, () => {});
  node.addEventListener("click", () => played++);

  swipe(node, 100);
  send(node, "click", { detail: 1 });

  assert.equal(played, 0);
});
