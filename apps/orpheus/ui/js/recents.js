/** The way back to the playlists and albums played last: in the sidebar, and on a phone's first page. */
import { element } from "./dom.js";
import { albumShortcut, ownAlbumCard } from "./entries.js";
import { playlistEntry } from "./library.js";
import { onPlaylists } from "./playlists.js";
import { sayError } from "./session.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

async function load() {
  let recent;
  try {
    recent = await invoke("recent_collections");
  } catch (error) {
    sayError(error);
    return;
  }
  element("recent-collections").replaceChildren(
    ...recent.map(({ playlist, album }) =>
      playlist ? playlistEntry(playlist, "shortcut") : albumShortcut(album),
    ),
  );
  element("home-recent").replaceChildren(
    ...recent.map(({ playlist, album }) =>
      playlist ? playlistEntry(playlist, "card") : ownAlbumCard(album),
    ),
  );
  element("recent-collections-heading").hidden = recent.length === 0;
  element("home-recent-heading").hidden = recent.length === 0;
}

export function openRecents() {
  onPlaylists(load);
  // What is started is heard a moment later, which tells the history.
  listen("history", load);
}
