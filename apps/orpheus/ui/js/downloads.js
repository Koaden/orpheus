/** The tracks kept on the device: which they are, and keeping or removing them. */
import { icon } from "./icons.js";
import { change } from "./playlists.js";
import { onRender, say, view } from "./session.js";
import { text } from "./texts.js";

/** The tracks and playlists being downloaded or removed. */
const busy = new Set();

export const isKept = (id) => view.downloaded?.includes(id) ?? false;
export const isBusy = (id) => busy.has(id);

async function perform(id, command, args, done) {
  if (busy.has(id)) return;
  busy.add(id);
  const { failed } = await change(command, args);
  busy.delete(id);
  if (!failed) say(text(done));
}

export function toggleDownload({ id }) {
  if (isKept(id)) return perform(id, "remove_download", { track: id }, "download.removed");
  say(text("download.busy"));
  return perform(id, "download", { track: id }, "download.done");
}

/**
 * The button that keeps a whole list on the device, or removes it, through the
 * two commands given. Returns what tells it which list it is about.
 */
export function listDownload(button, { download, remove }) {
  let id = null;
  let tracks = [];
  const allKept = () => tracks.length > 0 && tracks.every((track) => isKept(track.id));

  function paint() {
    const kept = allKept();
    button.hidden = tracks.length === 0;
    button.classList.toggle("busy", isBusy(id));
    button.setAttribute("aria-pressed", String(kept));
    button.setAttribute("aria-label", text(kept ? "download.remove" : "download.add"));
  }

  // Removing asks for a second press: getting the tracks again takes the network.
  async function press() {
    if (isBusy(id)) return;
    const kept = allKept();
    if (kept && button.dataset.sure !== id) {
      button.dataset.sure = id;
      say(text("download.removeSure"));
      return;
    }
    delete button.dataset.sure;
    if (!kept) say(text("download.busy"));
    const done = kept
      ? perform(id, remove, { id }, "download.removed")
      : perform(id, download, { id }, "download.done");
    paint();
    await done;
    paint();
  }

  button.addEventListener("click", press);
  return (nextId, nextTracks) => {
    if (nextId !== id) delete button.dataset.sure;
    id = nextId;
    tracks = nextTracks;
    paint();
  };
}

/** A line that starts with a mark when what it describes is on the device. */
export function markKept(line, kept) {
  const mark = icon("download");
  mark.classList.add("kept-mark");
  line.prepend(mark);
  line.classList.toggle("kept", kept);
}

export function followDownloads() {
  // Rows are drawn once: their mark follows the downloads from here.
  onRender(() => {
    for (const line of document.querySelectorAll("[data-kept]")) {
      line.classList.toggle("kept", isKept(line.dataset.kept));
    }
  });
}
