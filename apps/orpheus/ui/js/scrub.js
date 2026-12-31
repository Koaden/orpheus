/** A finger scrolling over a slider is not a finger moving it. */

/** How far a finger goes before it says which way it is going. */
const SLACK = 6;

/** Gives back whether the last touch was a scroll, once the slider has been put back. */
export function refuseScrolls(bar, putBack) {
  let touch = null;
  let scrolled = false;

  function giveUp() {
    if (!touch) return;
    scrolled = true;
    putBack(touch.value);
  }

  bar.addEventListener("pointerdown", ({ pointerType, clientX, clientY }) => {
    scrolled = false;
    touch = pointerType === "touch" ? { x: clientX, y: clientY, value: bar.value } : null;
  });
  bar.addEventListener("pointermove", ({ clientX, clientY }) => {
    if (!touch || scrolled) return;
    const across = Math.abs(clientX - touch.x);
    const down = Math.abs(clientY - touch.y);
    if (down > SLACK && down > across) giveUp();
    else if (across > SLACK) touch = null;
  });
  bar.addEventListener("pointercancel", giveUp);
  bar.addEventListener("input", () => {
    if (scrolled) giveUp();
  });
  bar.addEventListener("keydown", () => {
    touch = null;
    scrolled = false;
  });
  return () => scrolled;
}
