/** The sheet that says which playlists hold a track, and makes new ones. */
import { element } from "./dom.js";
import { icon } from "./icons.js";
import { artOf, change, nameOf, sizeOf } from "./playlists.js";
import { say } from "./session.js";
import { text } from "./texts.js";

const { invoke } = window.__TAURI__.core;

/** Null when the sheet only makes a playlist. */
let track = null;

function row(playlist) {
  const item = document.createElement("li");
  const button = document.createElement("button");
  const names = document.createElement("span");
  const title = document.createElement("span");
  const size = document.createElement("small");
  button.type = "button";
  button.className = "track choice";
  button.setAttribute("aria-pressed", String(playlist.holds));
  names.className = "track-names";
  title.textContent = nameOf(playlist);
  size.textContent = sizeOf(playlist.size);
  names.append(title, size);
  button.append(artOf(playlist), names, icon(playlist.holds ? "circle-check" : "circle"));
  button.addEventListener("click", async () => {
    await change("set_in_playlist", { id: playlist.id, track: track.id, held: !playlist.holds });
    await fill();
  });
  item.append(button);
  return item;
}

async function fill() {
  if (!track) return;
  try {
    const listed = await invoke("playlists", { track: track.id });
    element("picker-list").replaceChildren(...listed.map(row));
  } catch (error) {
    say(String(error), true);
  }
}

function showForm(shown) {
  element("new-playlist").hidden = shown;
  element("new-playlist-form").hidden = !shown;
  element("new-playlist-name").value = "";
  if (shown) element("new-playlist-name").focus();
}

/** Without a track, asks for the name of a new playlist. */
export async function openPicker(chosen = null) {
  track = chosen;
  element("picker-title").textContent = text(track ? "playlist.addTo" : "playlist.new");
  element("picker-list").replaceChildren();
  element("picker").showModal();
  showForm(!track);
  await fill();
}

async function create(event) {
  event.preventDefault();
  const name = element("new-playlist-name").value;
  if (!name.trim()) return;
  const { answer: id, failed } = await change("create_playlist", { name });
  if (failed) return;
  if (!track) return element("picker").close();
  await change("set_in_playlist", { id, track: track.id, held: true });
  showForm(false);
  await fill();
}

export function listenToPicker() {
  const sheet = element("picker");
  element("new-playlist").addEventListener("click", () => showForm(true));
  element("new-playlist-form").addEventListener("submit", create);
  sheet.addEventListener("click", (event) => {
    if (event.target === sheet) sheet.close();
  });
}
