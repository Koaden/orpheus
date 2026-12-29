import { element } from "./dom.js";
import { albumEntry, artistEntry } from "./entries.js";
import { onRender, run } from "./session.js";
import { resultRow } from "./tracks.js";

/** How many songs stand between the artist and the first album. */
const SONGS_BEFORE_ALBUMS = 3;

/** The chip pressed, none showing everything. */
let kind = null;
let found = { results: [], artists: [], albums: [], now: null };

function songs({ results, now }) {
  return results.map((track, index) => {
    const row = resultRow(track, index);
    row.classList.toggle("playing", track.id === now?.id);
    return row;
  });
}

function rows() {
  const { artists = [], albums = [] } = found;
  if (kind === "artists") return artists.map(artistEntry);
  if (kind === "albums") return albums.map(albumEntry);
  const listed = songs(found);
  if (kind === "songs") return listed;
  const releases = albums.map(albumEntry);
  return [
    ...artists.slice(0, 1).map(artistEntry),
    ...listed.slice(0, SONGS_BEFORE_ALBUMS),
    ...releases.slice(0, 1),
    ...listed.slice(SONGS_BEFORE_ALBUMS),
    ...releases.slice(1),
  ];
}

function show(next = found) {
  found = next;
  const { results, artists = [], albums = [] } = found;
  const nothing = results.length + artists.length + albums.length === 0;
  element("results").replaceChildren(...rows());
  element("search-chips").hidden = nothing;
  element("empty").hidden = !nothing;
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
    const field = element("search");
    pending += 1;
    field.classList.add("searching");
    await run("search", { query });
    pending -= 1;
    field.classList.toggle("searching", pending > 0);
  });
  for (const chip of document.querySelectorAll("[data-kind]")) {
    chip.addEventListener("click", () => press(chip));
  }
  onRender(show);
}
