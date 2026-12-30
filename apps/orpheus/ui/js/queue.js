import { desktop, element } from "./dom.js";
import { onRender, refresh } from "./session.js";
import { queueRow } from "./tracks.js";

function show({ queue, position, added }) {
  const current = queue[position];
  const byHand = queue.slice(position + 1, position + 1 + added);
  const coming = queue.slice(position + 1 + added);
  element("queue-empty").hidden = queue.length > 0;
  element("now-playing").hidden = !current;
  element("playing").replaceChildren(...(current ? [queueRow(current, true)] : []));
  element("by-hand").hidden = byHand.length === 0;
  element("added").replaceChildren(...byHand.map((track) => queueRow(track)));
  element("coming").hidden = coming.length === 0;
  element("upcoming").replaceChildren(...coming.map((track) => queueRow(track)));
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
