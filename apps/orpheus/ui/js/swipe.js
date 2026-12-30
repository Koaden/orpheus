const DEAD_ZONE = 12;
const REACH = 72;

/** Touch only: with a mouse, the same action is in the menu of the row. */
export function onSwipeRight(node, action) {
  let start = null;
  let travelled = 0;
  let swiped = false;

  function move(distance) {
    travelled = distance;
    node.style.transform = distance ? `translateX(${distance}px)` : "";
    node.classList.toggle("armed", distance >= REACH);
  }

  function finish() {
    start = null;
    node.classList.remove("swiping");
    move(0);
  }

  node.addEventListener("pointerdown", (event) => {
    swiped = false;
    start = event.pointerType === "touch" ? event.clientX : null;
  });
  node.addEventListener("pointermove", (event) => {
    // A row held to be moved goes up and down only.
    if (start === null || node.closest("[data-dragged]")) return;
    const distance = event.clientX - start;
    if (distance < DEAD_ZONE && !swiped) return;
    swiped = true;
    node.classList.add("swiping");
    move(Math.min(Math.max(distance, 0), REACH * 1.5));
  });
  node.addEventListener("pointerup", () => {
    if (travelled >= REACH) action();
    finish();
  });
  // The browser takes the gesture over to scroll the list.
  node.addEventListener("pointercancel", finish);
  // A swipe ends with a click, which would otherwise play the track.
  node.addEventListener(
    "click",
    (event) => {
      // A keyboard or screen reader click has no detail and follows no swipe.
      if (swiped && event.detail !== 0) event.stopImmediatePropagation();
      swiped = false;
    },
    { capture: true },
  );
}
