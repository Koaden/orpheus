/** The library, and what the first page shows of it. */

import { element } from "./dom.js";
import { markKept } from "./downloads.js";
import { albumEntry, artistEntry, ownAlbumCard } from "./entries.js";
import { openPicker } from "./picker.js";
import { openPlaylist } from "./playlist.js";
import { artOf, nameOf, onPlaylists, playlists, sizeOf } from "./playlists.js";
import { onRender, sayError, start, view } from "./session.js";
import { text } from "./texts.js";
import { playlistRow } from "./tracks.js";

const { invoke } = window.__TAURI__.core;

const TILES = 6;

/** The chip pressed, none showing everything. */
let filter = null;
let downloads = [];
/** Which tracks the list of downloads was last read for. */
let readFor = "";
let kept = { artists: [], albums: [] };
let keptFor = "";

export function playlistEntry(playlist, className, detail) {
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
    markKept(small, playlist.downloaded);
    names.append(small);
  }
  button.append(artOf(playlist), names);
  button.addEventListener("click", () => openPlaylist(playlist.id));
  item.append(button);
  return item;
}

function matches(words) {
  const wanted = element("library-filter").value.trim().toLowerCase();
  return words.toLowerCase().includes(wanted);
}

function showDownloads() {
  const rows = downloads
    .map((track, index) => {
      if (!matches(`${track.title} ${track.artist}`)) return null;
      const row = playlistRow(track, () => start("play_downloads", { index }, track));
      row.classList.toggle("playing", track.id === view.now?.id);
      return row;
    })
    .filter(Boolean);
  element("downloads").replaceChildren(...rows);
  element("downloads-empty").hidden = filter !== "downloads" || downloads.length > 0;
}

/** No chip pressed shows everything but the downloads, which are tracks. */
const shows = (kind) => filter === null || filter === kind;

function showLibrary() {
  const listed = shows("playlists") ? playlists.filter((one) => matches(nameOf(one))) : [];
  const artists = shows("artists") ? kept.artists.filter(({ name }) => matches(name)) : [];
  const albums = shows("albums")
    ? kept.albums.filter(({ title, artist }) => matches(`${title} ${artist}`))
    : [];
  element("library").replaceChildren(
    ...listed.map((playlist) =>
      playlistEntry(playlist, "track", text("playlist.kind", { size: sizeOf(playlist.size) })),
    ),
    ...artists.map((artist) => artistEntry(artist)),
    ...albums.map((album) => albumEntry(album)),
  );
  element("downloads").hidden = filter !== "downloads";
  showDownloads();
}

async function loadDownloads() {
  try {
    downloads = await invoke("downloads");
  } catch (error) {
    sayError(error);
    return;
  }
  showDownloads();
}

async function loadCollection() {
  try {
    kept = await invoke("collection");
  } catch (error) {
    sayError(error);
    return;
  }
  showLibrary();
  showHomeAlbums();
}

function showHomeAlbums() {
  element("home-albums").replaceChildren(...kept.albums.map(ownAlbumCard));
  element("home-albums-heading").hidden = kept.albums.length === 0;
}

function followView() {
  const collected = String([view.followed, view.kept_albums]);
  if (collected !== keptFor) {
    keptFor = collected;
    loadCollection();
  }
  const downloaded = String(view.downloaded ?? []);
  if (downloaded !== readFor) {
    readFor = downloaded;
    loadDownloads();
    return;
  }
  for (const row of element("downloads").children) {
    row.classList.toggle("playing", row.querySelector("[data-kept]").dataset.kept === view.now?.id);
  }
}

function press(chip) {
  filter = filter === chip.dataset.filter ? null : chip.dataset.filter;
  for (const other of document.querySelectorAll("[data-filter]")) {
    other.setAttribute("aria-pressed", String(other.dataset.filter === filter));
  }
  showLibrary();
}

function show() {
  showLibrary();
  element("tiles").replaceChildren(
    ...playlists.slice(0, TILES).map((playlist) => playlistEntry(playlist, "tile")),
  );
}

function toggleFilter() {
  const finder = element("library-finder");
  const field = element("library-filter");
  finder.hidden = !finder.hidden;
  field.value = "";
  finder.parentElement.classList.toggle("finding", !finder.hidden);
  if (!finder.hidden) field.focus();
  showLibrary();
}

export function openLibrary() {
  element("library-search").addEventListener("click", toggleFilter);
  element("library-cancel").addEventListener("click", toggleFilter);
  element("library-filter").addEventListener("input", showLibrary);
  element("library-new").addEventListener("click", () => openPicker());
  for (const chip of document.querySelectorAll("[data-filter]")) {
    chip.addEventListener("click", () => press(chip));
  }
  onPlaylists(show);
  onRender(followView);
}
