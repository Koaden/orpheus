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

export function downloadPlaylist(id) {
  say(text("download.busy"));
  return perform(id, "download_playlist", { id }, "download.done");
}

export function removePlaylistDownload(id) {
  return perform(id, "remove_playlist_download", { id }, "download.removed");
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
