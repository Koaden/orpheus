const DEAD_ZONE = 12;
const REACH = 72;

/** Touch only: with a mouse, the same actions are buttons or in the menu of the row. */
export function onSwipe(node, { right, left }) {
  let start = null;
  let travelled = 0;
  let swiped = false;

  function move(distance) {
    travelled = distance;
    node.style.transform = distance ? `translateX(${distance}px)` : "";
    node.classList.toggle("armed", Math.abs(distance) >= REACH);
    node.classList.toggle("leftward", distance < 0);
  }

  function finish() {
    start = null;
    node.classList.remove("swiping", "leftward");
    move(0);
  }

  node.addEventListener("pointerdown", (event) => {
    swiped = false;
    start = event.pointerType === "touch" ? event.clientX : null;
  });
  node.addEventListener("pointermove", (event) => {
    // A row held to be moved goes up and down only.
    if (start === null || node.closest("[data-dragged]")) return;
    const travel = event.clientX - start;
    const distance = left ? travel : Math.max(travel, 0);
    if (Math.abs(distance) < DEAD_ZONE && !swiped) return;
    swiped = true;
    node.classList.add("swiping");
    const furthest = REACH * 1.5;
    move(Math.min(Math.max(distance, left ? -furthest : 0), furthest));
  });
  node.addEventListener("pointerup", () => {
    if (travelled >= REACH) right();
    if (travelled <= -REACH) left();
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
