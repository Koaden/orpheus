/** The page of one playlist. */
import { tintOf } from "./cover.js";
import { element } from "./dom.js";
import {
  downloadPlaylist,
  isBusy,
  isKept,
  removePlaylistDownload,
} from "./downloads.js";
import { artOf, change, LIKED, nameOf, onPlaylists, playlists, sizeOf } from "./playlists.js";
import { onRender, say, start, view } from "./session.js";
import { back, showPage } from "./tabs.js";
import { text } from "./texts.js";
import { playlistRow } from "./tracks.js";

const { invoke } = window.__TAURI__.core;

let opened = null;
let tracks = [];

function total(seconds) {
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return text("playlist.minutes", { minutes });
  return text("playlist.hours", { hours: Math.floor(minutes / 60), minutes: minutes % 60 });
}

/** The page takes the colour of the cover, the liked songs that of their heart. */
function showArt(playlist) {
  const hero = element("playlist-hero");
  const art = artOf(playlist);
  hero.style.removeProperty("--hero");
  hero.classList.toggle("liked", playlist.id === LIKED);
  art.addEventListener("load", () => hero.style.setProperty("--hero", tintOf(art)));
  element("playlist-art").replaceChildren(art);
}

const allKept = () => tracks.length > 0 && tracks.every(({ id }) => isKept(id));

function showDownload() {
  const button = element("playlist-download");
  const kept = allKept();
  button.hidden = tracks.length === 0;
  button.classList.toggle("busy", isBusy(opened));
  button.setAttribute("aria-pressed", String(kept));
  button.setAttribute("aria-label", text(kept ? "download.remove" : "download.add"));
}

/** Removing asks for a second press: getting the tracks again takes the network. */
async function pressDownload() {
  const button = element("playlist-download");
  if (isBusy(opened)) return;
  if (allKept() && button.dataset.sure !== opened) {
    button.dataset.sure = opened;
    say(text("download.removeSure"));
    return;
  }
  delete button.dataset.sure;
  const done = allKept() ? removePlaylistDownload(opened) : downloadPlaylist(opened);
  showDownload();
  await done;
  showDownload();
}

function showRows() {
  const rows = tracks.map((track, index) => {
    const row = playlistRow(track, () => start("play_playlist", { id: opened, index }, track));
    row.classList.toggle("playing", track.id === view.now?.id);
    return row;
  });
  element("playlist-tracks").replaceChildren(...rows);
  showDownload();
}

/** Reads the playlist again, and leaves the page of one that is gone. */
async function load() {
  const playlist = playlists.find(({ id }) => id === opened);
  if (!playlist) return;
  try {
    tracks = await invoke("playlist", { id: opened });
  } catch (error) {
    say(String(error), true);
    return;
  }
  element("playlist-name").textContent = nameOf(playlist);
  element("playlist-size").textContent = text("playlist.kind", { size: sizeOf(tracks.length) });
  const seconds = tracks.reduce((sum, track) => sum + (track.seconds ?? 0), 0);
  element("playlist-length").textContent = seconds ? total(seconds) : "";
  element("playlist-play").hidden = tracks.length === 0;
  element("playlist-empty").hidden = tracks.length > 0;
  element("playlist-more").hidden = opened === LIKED;
  showArt({ ...playlist, cover: tracks[0]?.cover });
  showRows();
}

export function openPlaylist(id) {
  opened = id;
  tracks = [];
  delete element("playlist-download").dataset.sure;
  element("playlist-tracks").replaceChildren();
  showDownload();
  showPage("playlist");
  load();
}

function openDeletion() {
  element("delete-label").textContent = text("playlist.delete");
  delete element("playlist-delete").dataset.sure;
  element("playlist-menu").showModal();
}

/** Asks for a second press: nothing brings a playlist back. */
async function remove() {
  const button = element("playlist-delete");
  if (!button.dataset.sure) {
    button.dataset.sure = "true";
    element("delete-label").textContent = text("playlist.deleteSure");
    return;
  }
  element("playlist-menu").close();
  const { failed } = await change("delete_playlist", { id: opened });
  if (!failed) back();
}

export function openPlaylistPage() {
  const menu = element("playlist-menu");
  element("playlist-back").addEventListener("click", back);
  element("playlist-add").addEventListener("click", () => {
    showPage("search");
    element("query").focus();
  });
  element("playlist-download").addEventListener("click", pressDownload);
  element("playlist-play").addEventListener("click", () =>
    start("play_playlist", { id: opened, index: 0 }),
  );
  element("playlist-more").addEventListener("click", openDeletion);
  element("playlist-delete").addEventListener("click", remove);
  menu.addEventListener("click", (event) => {
    if (event.target === menu) menu.close();
  });
  onPlaylists(load);
  onRender(showRows);
}
