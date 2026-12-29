/** The sheet that says which playlists hold a track, and makes or renames them. */
import { element } from "./dom.js";
import { icon } from "./icons.js";
import { artOf, change, nameOf, sizeOf } from "./playlists.js";
import { say } from "./session.js";
import { text } from "./texts.js";

const { invoke } = window.__TAURI__.core;

/** Null when the sheet only names a playlist. */
let track = null;
/** The playlist being renamed. */
let renamed = null;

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

function open(title, submit) {
  element("picker-title").textContent = text(title);
  element("new-playlist-submit").textContent = text(submit);
  element("picker-list").replaceChildren();
  element("picker").showModal();
  showForm(!track);
}

/** Without a track, asks for the name of a new playlist. */
export async function openPicker(chosen = null) {
  track = chosen;
  renamed = null;
  open(track ? "playlist.addTo" : "playlist.new", "playlist.create");
  await fill();
}

export function openRenaming(playlist) {
  track = null;
  renamed = playlist;
  open("playlist.rename", "playlist.save");
  element("new-playlist-name").value = playlist.name;
  element("new-playlist-name").select();
}

async function create(event) {
  event.preventDefault();
  const name = element("new-playlist-name").value;
  if (!name.trim()) return;
  if (renamed) {
    const { failed } = await change("rename_playlist", { id: renamed.id, name });
    if (!failed) element("picker").close();
    return;
  }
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
