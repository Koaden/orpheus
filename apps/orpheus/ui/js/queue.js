import { iconButton } from "./buttons.js";
import { desktop, element } from "./dom.js";
import { icon } from "./icons.js";
import { drawRows, isDragging, movable } from "./reorder.js";
import { onRender, refresh, run } from "./session.js";
import { text } from "./texts.js";
import { queueRow } from "./tracks.js";

/** The position in the queue of the first track still to come. */
let ahead = 0;

const coming = () => [element("added"), element("upcoming")];

function comingRow(track) {
  const row = queueRow(track, () => run("skip_to_in_queue", { position: ahead + rowsBefore(row) }));
  const remove = iconButton("x", text("queue.remove", { title: track.title }), () =>
    run("remove_from_queue", { position: ahead + rowsBefore(row) }),
  );
  remove.classList.add("row-remove");
  row.dataset.key = track.id;
  const handle = icon("grip");
  handle.classList.add("row-handle");
  row.append(remove, handle);
  movable(row, coming(), (from, to) => run("move_in_queue", { from: ahead + from, to: ahead + to }));
  return row;
}

function rowsBefore(row) {
  return coming()
    .flatMap((list) => [...list.children])
    .indexOf(row);
}

function show({ queue, position, added }) {
  if (isDragging()) return;
  ahead = position + 1;
  const current = queue[position];
  const byHand = queue.slice(ahead, ahead + added);
  const rest = queue.slice(ahead + added);
  element("queue-empty").hidden = queue.length > 0;
  element("now-playing").hidden = !current;
  element("playing").replaceChildren(...(current ? [queueRow(current)] : []));
  element("by-hand").hidden = byHand.length === 0;
  drawRows(element("added"), byHand.map(comingRow));
  element("coming").hidden = rest.length === 0;
  drawRows(element("upcoming"), rest.map(comingRow));
}

/** A screen over the player, or on a computer a panel beside the page. */
function toggle() {
  const queue = element("queue");
  if (queue.open) return queue.close();
  if (desktop.matches) {
    queue.show();
    element("open-queue").setAttribute("aria-pressed", "true");
  } else {
    queue.showModal();
  }
  refresh();
}

export function openQueue() {
  element("open-queue").addEventListener("click", toggle);
  element("queue").addEventListener("close", () =>
    element("open-queue").removeAttribute("aria-pressed"),
  );
  // Only a modal dialog closes by itself on Escape.
  addEventListener("keydown", (event) => {
    const menuOpen = document.querySelector("dialog:modal");
    if (event.key === "Escape" && desktop.matches && !menuOpen) element("queue").close();
  });
  onRender(show);
}
