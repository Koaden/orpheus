/** The playlists wherever they are listed: library, first page and sidebar. */
import { element } from "./dom.js";
import { openPicker } from "./picker.js";
import { openPlaylist } from "./playlist.js";
import { artOf, nameOf, onPlaylists, playlists, sizeOf } from "./playlists.js";
import { text } from "./texts.js";

const TILES = 6;

function entry(playlist, className, detail) {
  const item = document.createElement("li");
  const button = document.createElement("button");
  const names = document.createElement("span");
  const title = document.createElement("span");
  button.type = "button";
  button.className = className;
  names.className = "track-names";
  title.textContent = nameOf(playlist);
  names.append(title);
  if (detail) {
    const small = document.createElement("small");
    small.textContent = detail;
    names.append(small);
  }
  button.append(artOf(playlist), names);
  button.addEventListener("click", () => openPlaylist(playlist.id));
  item.append(button);
  return item;
}

function filtered() {
  const wanted = element("library-filter").value.trim().toLowerCase();
  return playlists.filter((playlist) => nameOf(playlist).toLowerCase().includes(wanted));
}

function showLibrary() {
  element("library").replaceChildren(
    ...filtered().map((playlist) =>
      entry(playlist, "track", text("playlist.kind", { size: sizeOf(playlist.size) })),
    ),
  );
}

function show() {
  showLibrary();
  element("tiles").replaceChildren(
    ...playlists.slice(0, TILES).map((playlist) => entry(playlist, "tile")),
  );
  element("sidebar-playlists").replaceChildren(
    ...playlists.map((playlist) => entry(playlist, "shortcut")),
  );
}

function toggleFilter() {
  const field = element("library-filter");
  field.hidden = !field.hidden;
  field.value = "";
  if (!field.hidden) field.focus();
  showLibrary();
}

export function openLibrary() {
  element("library-search").addEventListener("click", toggleFilter);
  element("library-filter").addEventListener("input", showLibrary);
  element("library-new").addEventListener("click", () => openPicker());
  onPlaylists(show);
}
