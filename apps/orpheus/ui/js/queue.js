import { element } from "./dom.js";
import { onRender, refresh } from "./session.js";
import { queueRow } from "./tracks.js";

function show({ queue, position }) {
  const current = queue[position];
  const coming = queue.slice(position + 1);
  element("queue-empty").hidden = queue.length > 0;
  element("now-playing").hidden = !current;
  element("playing").replaceChildren(...(current ? [queueRow(current, true)] : []));
  element("coming").hidden = coming.length === 0;
  element("upcoming").replaceChildren(...coming.map((track) => queueRow(track)));
}

export function openQueue() {
  element("open-queue").addEventListener("click", () => {
    element("queue").showModal();
    refresh();
  });
  onRender(show);
}
