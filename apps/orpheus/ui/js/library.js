/** The library, and what the first page shows of it. */

import { element } from "./dom.js";
import { markKept } from "./downloads.js";
import { albumEntry, artistEntry, ownAlbumCard } from "./entries.js";
import { openPicker } from "./picker.js";
import { openPlaylist } from "./playlist.js";
import { artOf, nameOf, onPlaylists, playlists, sizeOf } from "./playlists.js";
import { onRender, sayError, start, view } from "./session.js";
import { showPage } from "./tabs.js";
import { text } from "./texts.js";
import { playlistRow } from "./tracks.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const TILES = 6;

/** The chip pressed, none showing everything. */
let filter = null;
let downloads = [];
/** Which tracks the list of downloads was last read for. */
let readFor = "";
let kept = { artists: [], albums: [] };
let keptFor = "";
/** Every track of the library, shown when their words are searched. */
let songs = [];
/** The playlists and albums played, most recent first. */
let played = [];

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

const wanted = () => element("library-filter").value.trim().toLowerCase();

const matches = (words) => words.toLowerCase().includes(wanted());

function songRows(tracks, play) {
  return tracks
    .map((track, index) => {
      if (!matches(`${track.title} ${track.artist}`)) return null;
      const row = playlistRow(track, () => play(track, index));
      row.classList.toggle("playing", track.id === view.now?.id);
      return row;
    })
    .filter(Boolean);
}

/** Says so when a search finds nothing, an empty list having its own words. */
function showNone() {
  const lists = ["library", "library-songs", "downloads"].map(element);
  const found = lists.some((list) => !list.hidden && list.children.length > 0);
  element("library-none").hidden = !wanted() || found;
}

function showDownloads() {
  const play = (track, index) => start("play_downloads", { index }, track);
  element("downloads").replaceChildren(...songRows(downloads, play));
  element("downloads-empty").hidden = filter !== "downloads" || downloads.length > 0;
  showNone();
}

function showSongs() {
  const play = (track) => start("play_song", { track: track.id }, track);
  const searched = filter === null && wanted();
  element("library-songs").replaceChildren(...(searched ? songRows(songs, play) : []));
}

/** No chip pressed shows everything but the downloads, which are tracks. */
const shows = (kind) => filter === null || filter === kind;

/** What was played last comes first, the rest keeps its order. */
function lastPlayedFirst(entries) {
  const rank = ([id]) => {
    const index = played.indexOf(id);
    return index < 0 ? played.length : index;
  };
  return entries.sort((one, other) => rank(one) - rank(other)).map(([, item]) => item);
}

function showLibrary() {
  const listed = shows("playlists") ? playlists.filter((one) => matches(nameOf(one))) : [];
  const artists = shows("artists") ? kept.artists.filter(({ name }) => matches(name)) : [];
  const albums = shows("albums")
    ? kept.albums.filter(({ title, artist }) => matches(`${title} ${artist}`))
    : [];
  const detail = (playlist) => text("playlist.kind", { size: sizeOf(playlist.size) });
  element("library").replaceChildren(
    ...lastPlayedFirst([
      ...listed.map((one) => [one.id, playlistEntry(one, "track", detail(one))]),
      ...artists.map((one) => [one.id, artistEntry(one)]),
      ...albums.map((one) => [one.id, albumEntry(one)]),
    ]),
  );
  element("downloads").hidden = filter !== "downloads";
  showSongs();
  showDownloads();
}

/** What the library holds, and what was played. */
async function loadContent() {
  try {
    [songs, played] = await Promise.all([invoke("songs"), invoke("played")]);
  } catch (error) {
    sayError(error);
    return;
  }
  showLibrary();
}

async function loadDownloads() {
  try {
    downloads = await invoke("downloads");
  } catch (error) {
    sayError(error);
    return;
  }
  showDownloads();
  // A download outside any playlist is part of what is searched.
  loadContent();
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
  const rows = [...element("library-songs").children, ...element("downloads").children];
  for (const row of rows) {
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

/** The library, on its downloads. */
export function showDownloaded() {
  if (filter !== "downloads") press(document.querySelector('[data-filter="downloads"]'));
  showPage("library");
}

function show() {
  showLibrary();
  loadContent();
  element("tiles").replaceChildren(
    ...playlists.slice(0, TILES).map((playlist) => playlistEntry(playlist, "tile")),
  );
}

export function openLibrary() {
  element("library-finder").addEventListener("submit", (event) => {
    event.preventDefault();
    element("library-filter").blur();
  });
  element("library-filter").addEventListener("input", showLibrary);
  element("library-new").addEventListener("click", () => openPicker());
  for (const chip of document.querySelectorAll("[data-filter]")) {
    chip.addEventListener("click", () => press(chip));
  }
  onPlaylists(show);
  onRender(followView);
  // What is started is heard a moment later, which tells the history.
  listen("history", loadContent);
}
