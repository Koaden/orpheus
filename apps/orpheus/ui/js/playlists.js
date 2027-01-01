/** The playlists as last read, and how they look in lists. */
import { coverImage } from "./cover.js";
import { genreArt, genreOf } from "./genre-art.js";
import { icon } from "./icons.js";
import { run, sayError } from "./session.js";
import { language, text } from "./texts.js";

const { invoke } = window.__TAURI__.core;

export let playlists = [];
const renderers = [];

export function onPlaylists(renderer) {
  renderers.push(renderer);
}

export async function reloadPlaylists() {
  try {
    playlists = await invoke("playlists");
  } catch (error) {
    sayError(error);
    return;
  }
  for (const renderer of renderers) renderer(playlists);
}

/** Runs a command that changes a playlist, then shows the playlists as they are. */
export async function change(command, args) {
  const result = await run(command, args);
  await reloadPlaylists();
  return result;
}

export function nameOf(playlist) {
  return playlist.name ?? text("playlist.liked");
}

export function sizeOf(count) {
  const one = new Intl.PluralRules(language).select(count) === "one";
  return text(one ? "playlist.song" : "playlist.songs", { count });
}

export function lengthOf(seconds) {
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return text("playlist.minutes", { minutes });
  return text("playlist.hours", { hours: Math.floor(minutes / 60), minutes: minutes % 60 });
}

/** A hue of its own, the same at every launch. */
export function hueOf(playlist) {
  return [...playlist.id].reduce((hue, sign) => (hue * 31 + sign.charCodeAt(0)) % 360, 0);
}

function frame(className, ...content) {
  const art = document.createElement("span");
  art.className = `cover ${className}`;
  art.append(...content);
  return art;
}

/** A tile takes the size of the mosaic, not the one given to a cover. */
function tile(url) {
  const picture = coverImage(url);
  picture.className = "";
  return picture;
}

/** The liked songs have a heart, an empty playlist the first letter of its name. */
export function artOf(playlist) {
  if (playlist.liked) return frame("liked-art", icon("heart"));
  const genre = !playlist.pictured && genreOf(playlist.mix);
  if (genre) return genreArt(genre);
  if (playlist.art.length > 1) return frame("mosaic", ...playlist.art.map(tile));
  if (playlist.art.length === 1) return coverImage(playlist.art[0]);
  const [initial = ""] = nameOf(playlist);
  const art = frame("initial-art");
  art.dataset.initial = initial.toUpperCase();
  art.style.setProperty("--hue", hueOf(playlist));
  return art;
}

/** The picture the colour of a page can be read from, if the art has one. */
export function pictureOf(art) {
  return art.matches("img") ? art : art.querySelector("img");
}
