/**
 * Moves a row: dragged by its handle or held anywhere else, or with Alt and the arrows
 * of a keyboard.
 */
import { refresh } from "./session.js";

const STEPS = { ArrowUp: -1, ArrowDown: 1 };
/** How far a mouse goes before a click becomes a drag. */
const SLACK = 5;
/** A finger wavers more than a mouse while it holds still. */
const TOUCH_SLACK = 10;
/** How long a finger stays before it holds the row, rather than scrolls the list. */
const HOLD_MS = 250;

let dragging = false;

/** The lists must not be drawn again while one of their rows is held. */
export const isDragging = () => dragging;

/**
 * Lets a row be moved. `lists` are read as a single list, and `move` is told the place
 * the row left and the one it took there.
 */
export function movable(row, lists, move) {
  const rows = () => lists.flatMap((list) => [...list.children]);
  let dragged = false;

  row.classList.add("movable");
  // A row with nothing to press is reached on its own.
  if (!row.querySelector("button.track")) row.tabIndex = 0;
  row.setAttribute("aria-keyshortcuts", "Alt+ArrowUp Alt+ArrowDown");

  row.addEventListener("keydown", (event) => {
    const step = event.altKey && STEPS[event.key];
    if (!step) return;
    event.preventDefault();
    const from = rows().indexOf(row);
    const to = from + step;
    if (to >= 0 && to < rows().length) move(from, to);
  });

  row.addEventListener("pointerdown", (event) => {
    dragged = false;
    // The buttons of a row keep their own gesture.
    if (event.button !== 0 || dragging || event.target.closest(".icon-button")) return;
    // The handle is there to be dragged: no need to tell it from a press or a scroll.
    if (event.target.closest(".row-handle")) {
      dragged = true;
      return drag(row, rows, move);
    }
    const listening = new AbortController();
    const { signal } = listening;
    const touch = event.pointerType === "touch";
    const far = ({ clientX, clientY }) =>
      Math.hypot(clientX - event.clientX, clientY - event.clientY) > (touch ? TOUCH_SLACK : SLACK);
    const take = () => {
      listening.abort();
      // Drawn again meanwhile: this row is no longer the one on screen.
      if (!row.isConnected) return;
      dragged = true;
      drag(row, rows, move);
    };
    const hold = touch ? setTimeout(take, HOLD_MS) : undefined;
    const give = () => {
      clearTimeout(hold);
      listening.abort();
    };
    addEventListener(
      "pointermove",
      (moved) => {
        if (!far(moved)) return;
        if (touch) give();
        else take();
      },
      { signal },
    );
    addEventListener("pointerup", give, { signal });
    addEventListener("pointercancel", give, { signal });
  });

  // A held row no longer scrolls the list under the finger.
  row.addEventListener(
    "touchmove",
    (event) => {
      if (row.dataset.dragged) event.preventDefault();
    },
    { passive: false },
  );
  // Neither the picture dragged away on its own nor the menu of a long press.
  row.addEventListener("dragstart", (event) => event.preventDefault());
  row.addEventListener("contextmenu", (event) => event.preventDefault());
  // A drag ends with a click, which would otherwise play the track.
  row.addEventListener(
    "click",
    (event) => {
      // A keyboard or screen reader click has no detail and follows no drag.
      if (dragged && event.detail !== 0) event.stopPropagation();
      dragged = false;
    },
    { capture: true },
  );
}

// Followed on the window: a row moved from one list to another loses the pointer.
function drag(row, rows, move) {
  const from = rows().indexOf(row);
  const listening = new AbortController();
  dragging = true;
  row.dataset.dragged = "true";

  function follow({ clientX, clientY }) {
    const under = document.elementFromPoint(clientX, clientY)?.closest("li");
    const all = rows();
    if (!under || under === row || !all.includes(under)) return;
    if (all.indexOf(under) > all.indexOf(row)) under.after(row);
    else under.before(row);
    under.scrollIntoView({ block: "nearest" });
  }

  function finish(kept) {
    listening.abort();
    dragging = false;
    delete row.dataset.dragged;
    const to = rows().indexOf(row);
    if (kept && to !== from) move(from, to);
    // Draws what was held back, and puts an abandoned row back.
    else refresh();
  }

  const { signal } = listening;
  addEventListener("pointermove", follow, { signal });
  addEventListener("pointerup", () => finish(true), { signal });
  addEventListener("pointercancel", () => finish(false), { signal });
}

/** A picture already on screen is moved to its new row: a new one would blink. */
function keepPictures(list, rows) {
  const shown = new Map(
    [...list.querySelectorAll("img[src]")].map((picture) => [picture.getAttribute("src"), picture]),
  );
  for (const picture of rows.flatMap((row) => [...row.querySelectorAll("img[src]")])) {
    const kept = shown.get(picture.getAttribute("src"));
    if (kept) picture.replaceWith(kept);
    shown.delete(picture.getAttribute("src"));
  }
}

/** Draws the rows of a list, leaving the keyboard on the row it was on. */
export function drawRows(list, rows) {
  const focused = list.contains(document.activeElement) ? document.activeElement : null;
  const key = focused ? focused.closest("li").dataset.key : null;
  const onTrack = focused?.matches("button.track");
  keepPictures(list, rows);
  list.replaceChildren(...rows);
  if (!key) return;
  const row = rows.find((row) => row.dataset.key === key);
  if (row && (onTrack || focused.matches("li"))) (row.querySelector("button.track") ?? row).focus();
}
