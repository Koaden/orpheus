const DEAD_ZONE = 12;
const CLOSE_AT = 120;

/** A screen follows the finger down, and closes when pulled far enough. */
export function closeOnSwipeDown(screen) {
  let start = null;
  let travelled = 0;
  let dragging = false;

  function finish(close) {
    start = null;
    screen.classList.remove("dragging");
    screen.style.translate = "";
    if (close) screen.close();
  }

  screen.addEventListener("touchstart", (event) => {
    travelled = 0;
    dragging = false;
    const scrolled = event.target.closest(".screen-body")?.scrollTop > 0;
    // A slider keeps the finger, a scrolled list scrolls back up first,
    // and only what covers the page can be pulled away.
    const busy = event.touches.length > 1 || scrolled || event.target.closest("input, select");
    start =
      busy || !screen.matches(":modal")
        ? null
        : { x: event.touches[0].clientX, y: event.touches[0].clientY };
  });
  screen.addEventListener(
    "touchmove",
    (event) => {
      // What is under the finger may have taken it, as a row being moved does.
      if (!start || event.defaultPrevented) return;
      const across = event.touches[0].clientX - start.x;
      const down = event.touches[0].clientY - start.y;
      if (!dragging) {
        if (!across && !down) return;
        // Not downwards, or the browser is already scrolling: left to it.
        if (down <= Math.abs(across) || !event.cancelable) {
          start = null;
          return;
        }
        dragging = true;
      }
      event.preventDefault();
      travelled = Math.max(down - DEAD_ZONE, 0);
      screen.classList.add("dragging");
      screen.style.translate = `0 ${travelled}px`;
    },
    { passive: false },
  );
  screen.addEventListener("touchend", () => finish(travelled >= CLOSE_AT));
  screen.addEventListener("touchcancel", () => finish(false));
}
