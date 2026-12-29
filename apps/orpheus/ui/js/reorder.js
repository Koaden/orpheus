/** Moves a row by its grip: dragged, or with the arrows of a keyboard. */
import { iconButton } from "./buttons.js";
import { refresh } from "./session.js";
import { text } from "./texts.js";

const STEPS = { ArrowUp: -1, ArrowDown: 1 };

let dragging = false;

/** The lists must not be drawn again while a finger holds one of their rows. */
export const isDragging = () => dragging;

/**
 * The grip of a row. `lists` are read as a single list, and `move` is told the place
 * the row left and the one it took there.
 */
export function gripButton(title, lists, move) {
  const grip = iconButton("grip", text("list.move", { title }), () => {});
  grip.classList.add("grip");
  const rows = () => lists.flatMap((list) => [...list.children]);
  const row = () => grip.closest("li");

  grip.addEventListener("keydown", (event) => {
    const step = STEPS[event.key];
    if (!step) return;
    event.preventDefault();
    const from = rows().indexOf(row());
    const to = from + step;
    if (to >= 0 && to < rows().length) move(from, to);
  });
  // Neither the swipe of the row nor the one that closes the screen.
  grip.addEventListener("touchstart", (event) => event.stopPropagation(), { passive: true });
  grip.addEventListener("pointerdown", (event) => {
    event.stopPropagation();
    if (event.button !== 0 || dragging) return;
    event.preventDefault();
    drag(row(), rows, move);
  });
  return grip;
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

/** Draws the rows of a list, leaving the keyboard on the grip it was on. */
export function drawRows(list, rows) {
  const focused = list.contains(document.activeElement) && document.activeElement.matches(".grip");
  const key = focused ? document.activeElement.closest("li").dataset.key : null;
  list.replaceChildren(...rows);
  if (key) rows.find((row) => row.dataset.key === key)?.querySelector(".grip").focus();
}
