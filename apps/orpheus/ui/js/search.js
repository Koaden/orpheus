import { openAlbum } from "./album.js";
import { openArtist } from "./artist.js";
import { element } from "./dom.js";
import { albumEntry, artistCard, artistEntry, foundAlbumCard } from "./entries.js";
import { onRender, run, sayError, start } from "./session.js";
import { text } from "./texts.js";
import { resultRow } from "./tracks.js";

const { invoke } = window.__TAURI__.core;

/** How many songs stand between the artist and the first album. */
const SONGS_BEFORE_ALBUMS = 3;

/** What a chip keeps of the recent searches. */
const KINDS = { songs: "track", artists: "artist", albums: "album" };

/** The chip pressed, none showing everything. */
let kind = null;
let found = { results: [], artists: [], albums: [], now: null };
/** What was picked from earlier searches, shown while there is nothing else to. */
let picked = [];
/** The field was emptied since the last search. */
let cleared = false;

async function loadPicked() {
  try {
    picked = await invoke("recent_searches");
  } catch (error) {
    sayError(error);
    return;
  }
  show();
}

async function pick(command, args, track) {
  await (track ? start(command, args, track) : run(command, args));
  await loadPicked();
}

function artist(one, shown = artistEntry) {
  return shown(one, () => {
    openArtist(one.id);
    pick("pick_artist", { id: one.id });
  });
}

function album(one, shown = albumEntry) {
  return shown(one, () => {
    openAlbum(one.id);
    pick("pick_album", { id: one.id });
  });
}

function playable(track, action, now) {
  const row = resultRow(track, action);
  row.classList.toggle("playing", track.id === now?.id);
  return row;
}

function songs({ results, now }) {
  return results.map((track, index) => playable(track, () => pick("play", { index }, track), now));
}

function recentRows() {
  // A pick is named after its kind, the chips after several of them.
  const asked = picked.filter((one) => !kind || one[KINDS[kind]]);
  if (!asked.length) return [];
  const rows = asked.map((one) => {
    if (one.artist) return artist(one.artist);
    if (one.album) return album(one.album);
    const track = one.track;
    return playable(track, () => pick("play_picked", { track: track.id }, track), found.now);
  });
  return [heading("search.recent", "recent-searches-heading"), ...rows];
}

function heading(key, className) {
  const item = document.createElement("li");
  const title = document.createElement("h2");
  item.className = className;
  title.className = "list-heading";
  title.textContent = text(key);
  item.append(title);
  return item;
}

function rows() {
  const { artists = [], albums = [] } = found;
  if (kind === "artists") return artists.map((one) => artist(one));
  if (kind === "albums") return albums.map((one) => album(one));
  const listed = songs(found);
  if (kind === "songs") return listed;
  const releases = [
    ...artists.slice(0, 1).map((one) => artist(one)),
    ...albums.map((one) => album(one)),
  ];
  // Where there is a mouse they have a row of their own, under the songs.
  for (const release of releases) release.classList.add("mobile-only");
  const first = artists.length ? 1 : 0;
  return [
    ...(listed.length ? [heading("search.songs", "desktop-only")] : []),
    ...releases.slice(0, first),
    ...listed.slice(0, SONGS_BEFORE_ALBUMS),
    ...releases.slice(first, first + 1),
    ...listed.slice(SONGS_BEFORE_ALBUMS),
    ...releases.slice(first + 1),
  ];
}

/** The artists and albums in a row, unless one kind alone is asked for. */
function rail() {
  const { artists = [], albums = [] } = found;
  if (kind) return [];
  return [
    ...artists.slice(0, 1).map((one) => artist(one, artistCard)),
    ...albums.map((one) => album(one, foundAlbumCard)),
  ];
}

function show(next = found) {
  found = next;
  const { results, artists = [], albums = [] } = found;
  const nothing = results.length + artists.length + albums.length === 0;
  const blank = cleared || nothing;
  element("results").classList.toggle("recent", blank);
  const recent = blank ? recentRows() : [];
  element("results").replaceChildren(...(blank ? recent : rows()));
  const releases = blank ? [] : rail();
  element("releases").replaceChildren(...releases);
  element("found-releases").hidden = releases.length === 0;
  element("search-chips").hidden = blank && picked.length === 0;
  element("empty").hidden = !blank || recent.length > 0;
}

function press(chip) {
  kind = kind === chip.dataset.kind ? null : chip.dataset.kind;
  for (const other of document.querySelectorAll("[data-kind]")) {
    other.setAttribute("aria-pressed", String(other.dataset.kind === kind));
  }
  show();
}

let pending = 0;

export function openSearch() {
  element("search").addEventListener("submit", async (event) => {
    event.preventDefault();
    const query = element("query").value.trim();
    if (!query) return;
    element("query").blur();
    cleared = false;
    const page = document.querySelector('section[data-page="search"]');
    pending += 1;
    page.classList.add("pending");
    await run("search", { query });
    pending -= 1;
    page.classList.toggle("pending", pending > 0);
  });
  element("query").addEventListener("input", ({ target }) => {
    if (target.value || cleared) return;
    cleared = true;
    show();
  });
  for (const chip of document.querySelectorAll("[data-kind]")) {
    chip.addEventListener("click", () => press(chip));
  }
  onRender(show);
  loadPicked();
}
