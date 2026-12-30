/** The playlists as last read, and how they look in lists. */
import { coverImage } from "./cover.js";
import { icon } from "./icons.js";
import { run, say } from "./session.js";
import { text } from "./texts.js";

const { invoke } = window.__TAURI__.core;

export const LIKED = "liked";
export let playlists = [];
const renderers = [];

export function onPlaylists(renderer) {
  renderers.push(renderer);
}

export async function reloadPlaylists() {
  try {
    playlists = await invoke("playlists");
  } catch (error) {
    say(String(error), true);
    return;
  }
  renderers.forEach((renderer) => renderer(playlists));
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
  return text(count === 1 ? "playlist.song" : "playlist.songs", { count });
}

export function lengthOf(seconds) {
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return text("playlist.minutes", { minutes });
  return text("playlist.hours", { hours: Math.floor(minutes / 60), minutes: minutes % 60 });
}

/** The liked songs have a heart, the others the cover of their first track. */
export function artOf(playlist) {
  if (playlist.id !== LIKED) return coverImage(playlist.cover);
  const art = document.createElement("span");
  art.className = "cover liked-art";
  art.append(icon("heart"));
  return art;
}
