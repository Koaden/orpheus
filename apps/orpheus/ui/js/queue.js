import { iconButton } from "./buttons.js";
import { closeOnEscape, desktop, element } from "./dom.js";
import { icon } from "./icons.js";
import { drawRows, isDragging, movable } from "./reorder.js";
import { onRender, refresh, render, run, start, view } from "./session.js";
import { text } from "./texts.js";
import { queueRow, swipeable } from "./tracks.js";

/** The position in the queue of the first track still to come. */
let ahead = 0;

const coming = () => [element("added"), element("upcoming")];

function comingRow(track) {
  const row = queueRow(track, () => jump(ahead + rowsBefore(row), track));
  const drop = () => takeOut(ahead + rowsBefore(row));
  const remove = iconButton("x", text("queue.remove", { title: track.title }), drop);
  remove.classList.add("row-remove");
  row.dataset.key = track.id;
  const handle = icon("grip");
  handle.classList.add("row-handle");
  row.append(remove, handle);
  swipeable(row, track, drop);
  movable(row, coming(), (from, to) =>
    run("move_in_queue", { from: ahead + from, to: ahead + to }),
  );
  return row;
}

// The queue moves at once: the sound takes a moment to load.
function jump(position, track) {
  const added = Math.max(0, view.added - (position - view.position));
  const following = view.queue[position + 1] ?? null;
  render({ ...view, position, added, following });
  start("skip_to_in_queue", { position }, track);
}

function takeOut(position) {
  const byHand = position - view.position <= view.added;
  const queue = view.queue.filter((_, at) => at !== position);
  render({ ...view, queue, added: view.added - (byHand ? 1 : 0) });
  run("remove_from_queue", { position });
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
  element("next-up").addEventListener("click", toggle);
  element("queue").addEventListener("close", () =>
    element("open-queue").removeAttribute("aria-pressed"),
  );
  closeOnEscape("queue");
  onRender(show);
}
