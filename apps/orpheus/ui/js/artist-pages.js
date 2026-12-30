/**
 * Whether a track's artist has a page. A song's always does; who put a video online is
 * often a mere channel, which is asked about once and remembered.
 */
import { refresh } from "./session.js";

const { invoke } = window.__TAURI__.core;

const STORE = "artist-pages";
const known = new Map(Object.entries(JSON.parse(localStorage.getItem(STORE) ?? "{}")));
const asked = new Set();
/** One question at a time, to leave the others free for the music. */
let asking = Promise.resolve();

/** A video only has a frame for a picture, where a song has its art. */
const isSong = ({ cover }) => Boolean(cover) && !cover.includes("i.ytimg.com/vi/");

/** The artist the track leads to, or null while there is none to show. */
export function artistPageOf(track) {
  const id = track?.artist_id;
  if (!id) return null;
  if (known.has(id)) return known.get(id) ? id : null;
  if (isSong(track)) return id;
  ask(id);
  return null;
}

export function rememberArtistPage(id, found) {
  known.set(id, found);
  localStorage.setItem(STORE, JSON.stringify(Object.fromEntries(known)));
  for (const name of document.querySelectorAll(`[data-artist-name="${CSS.escape(id)}"]`)) {
    name.classList.toggle("artist-link", found);
  }
  refresh();
}

function ask(id) {
  if (asked.has(id)) return;
  asked.add(id);
  asking = asking.then(async () => {
    try {
      rememberArtistPage(id, await invoke("has_artist_page", { id }));
    } catch (error) {
      // Offline, say: no link for now, and the next launch asks again.
      console.error(error);
    }
  });
}
