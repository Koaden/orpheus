/** What scrolls: fades on the sides with more to see, a rubber band past the ends, arrows along a row. */

const STRETCH = 48;
const GIVE = 0.4;
/** How long without the wheel before the band lets go. */
const HELD = 90;
const FADED = ".scroll-x, .scroll-y";
// The lyrics follow the song by themselves.
const SCROLLERS = ".scroll-x, .scroll-y:not(.lyrics)";

/** Whether there is more to see before and after what shows. */
export function sidesLeft(position, shown, content) {
  return { before: position >= 1, after: position + shown < content - 1 };
}

/** How far the band is stretched once pushed further: the further, the harder. */
export function stretched(from, push) {
  const next = from + push * GIVE * (1 - Math.abs(from) / STRETCH);
  return Math.max(-STRETCH, Math.min(STRETCH, next));
}

function isRow(scroller) {
  return scroller.matches(".scroll-x");
}

function sidesOf(scroller) {
  return isRow(scroller)
    ? sidesLeft(scroller.scrollLeft, scroller.clientWidth, scroller.scrollWidth)
    : sidesLeft(scroller.scrollTop, scroller.clientHeight, scroller.scrollHeight);
}

/** A wheel goes down: it moves a row sideways only with the shift key. */
function wheelAlong(scroller, event) {
  if (!isRow(scroller)) return event.shiftKey ? 0 : event.deltaY;
  return event.shiftKey ? event.deltaY || event.deltaX : event.deltaX;
}

/** The nearest scroller that goes the way of what moves. */
function closest(target, goesAlong) {
  let scroller = target.closest?.(SCROLLERS);
  while (scroller && !goesAlong(scroller)) {
    scroller = scroller.parentElement.closest(SCROLLERS);
  }
  return scroller;
}

/** Only what scrolls, and only past the end it is already at. */
function atEnd(scroller, delta) {
  const { before, after } = sidesOf(scroller);
  return (before || after) && !(delta < 0 ? before : after);
}

/** The colour of a page about one thing reaches its top: stretching there would tear it off. */
function holdsAtTop(scroller, delta) {
  return delta < 0 && Boolean(scroller.querySelector(":scope > section:not([hidden]) > .hero"));
}

function listenToPushes(still) {
  const bands = new Map();

  function release(scroller) {
    const { offset, timer } = bands.get(scroller);
    clearTimeout(timer);
    bands.delete(scroller);
    for (const child of scroller.children) {
      child.style.translate = "";
      child.animate(
        { translate: [isRow(scroller) ? `${offset}px 0` : `0 ${offset}px`, "0 0"] },
        { duration: 450, easing: "cubic-bezier(0.22, 1.2, 0.36, 1)" },
      );
    }
  }

  function push(scroller, delta) {
    const band = bands.get(scroller) ?? { offset: 0 };
    clearTimeout(band.timer);
    band.offset = stretched(band.offset, -delta);
    bands.set(scroller, band);
    const translate = isRow(scroller) ? `${band.offset}px 0` : `0 ${band.offset}px`;
    for (const child of scroller.children) child.style.translate = translate;
    return band;
  }

  document.addEventListener(
    "wheel",
    (event) => {
      const scroller = closest(event.target, (each) => wheelAlong(each, event));
      if (!scroller || still.matches) return;
      const delta = wheelAlong(scroller, event);
      if (atEnd(scroller, delta) && !holdsAtTop(scroller, delta)) {
        push(scroller, delta).timer = setTimeout(() => release(scroller), HELD);
      }
    },
    { capture: true, passive: true },
  );

  // A finger holds the band until it is lifted.
  let finger = null;
  const at = ({ touches: [{ clientX, clientY }] }) => ({ x: clientX, y: clientY });
  const drop = () => {
    finger = null;
    for (const scroller of [...bands.keys()]) release(scroller);
  };

  document.addEventListener(
    "touchstart",
    (event) => {
      finger = event.touches.length > 1 || event.target.closest("input") ? null : at(event);
    },
    { passive: true },
  );
  // Heard last: a screen being pulled down, or a row being moved, has taken the finger.
  document.addEventListener(
    "touchmove",
    (event) => {
      if (!finger || event.defaultPrevented || still.matches) return;
      const { x, y } = at(event);
      const across = x - finger.x;
      const down = y - finger.y;
      finger = { x, y };
      const sideways = Math.abs(across) > Math.abs(down);
      const scroller = closest(event.target, (each) => isRow(each) === sideways);
      const delta = -(sideways ? across : down);
      if (scroller && delta && atEnd(scroller, delta) && !holdsAtTop(scroller, delta)) {
        push(scroller, delta);
      }
    },
    { passive: true },
  );
  document.addEventListener("touchend", drop);
  document.addEventListener("touchcancel", drop);
}

function mark(scroller) {
  const { before, after } = sidesOf(scroller);
  scroller.toggleAttribute("data-before", before);
  scroller.toggleAttribute("data-after", after);
}

/** A list changes its sides as it scrolls, as it is filled and as it is resized. */
function watchSides() {
  const stale = new Set();
  function markSoon(scroller) {
    if (!stale.size) {
      requestAnimationFrame(() => {
        for (const each of stale) mark(each);
        stale.clear();
      });
    }
    stale.add(scroller);
  }

  const resized = new ResizeObserver((entries) => {
    for (const { target } of entries) markSoon(target);
  });
  for (const scroller of document.querySelectorAll(FADED)) {
    resized.observe(scroller);
    new MutationObserver(() => markSoon(scroller)).observe(scroller, {
      subtree: true,
      childList: true,
      attributeFilter: ["hidden"],
    });
  }
  document.addEventListener(
    "scroll",
    ({ target }) => {
      if (target.matches?.(FADED)) mark(target);
    },
    { capture: true, passive: true },
  );
}

function showArrows(rail) {
  const { before, after } = sidesOf(rail.querySelector(".scroll-x"));
  rail.querySelector(".rail-back").hidden = !before;
  rail.querySelector(".rail-forward").hidden = !after;
}

function listenToArrows(still) {
  for (const rail of document.querySelectorAll(".rail")) {
    const row = rail.querySelector(".scroll-x");
    for (const [arrow, way] of [
      [".rail-back", -1],
      [".rail-forward", 1],
    ]) {
      rail.querySelector(arrow).addEventListener("click", () => {
        row.scrollBy({
          left: way * row.clientWidth * 0.8,
          behavior: still.matches ? "auto" : "smooth",
        });
      });
    }
    row.addEventListener("scroll", () => showArrows(rail), { passive: true });
    rail.addEventListener("pointerenter", () => showArrows(rail));
    rail.addEventListener("focusin", () => showArrows(rail));
  }
}

export function openScrolling() {
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  watchSides();
  listenToPushes(still);
  listenToArrows(still);
}
