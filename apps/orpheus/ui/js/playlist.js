/** The page of one playlist. */
import { tintOf } from "./cover.js";
import { element } from "./dom.js";
import { listDownload } from "./downloads.js";
import { showMenu } from "./menu.js";
import { openRenaming } from "./picker.js";
import { shrink } from "./picture.js";
import {
  artOf,
  change,
  hueOf,
  lengthOf,
  LIKED,
  nameOf,
  onPlaylists,
  pictureOf,
  playlists,
  sizeOf,
} from "./playlists.js";
import { drawRows, gripButton, isDragging } from "./reorder.js";
import { onRender, say, start, view } from "./session.js";
import { back, showPage } from "./tabs.js";
import { text } from "./texts.js";
import { playlistRow } from "./tracks.js";

const { invoke } = window.__TAURI__.core;

let opened = null;
let tracks = [];
let showDownload;

/** The page takes the colour of the art: the cover, the heart or the letter's. */
function showArt(playlist) {
  const hero = element("playlist-hero");
  const art = artOf(playlist);
  const picture = pictureOf(art);
  hero.style.removeProperty("--hero");
  hero.classList.toggle("liked", playlist.id === LIKED);
  if (picture) {
    // A picture that was replaced while loading must not colour the page.
    picture.addEventListener("load", () => {
      if (picture.isConnected) hero.style.setProperty("--hero", tintOf(picture));
    });
  } else if (playlist.id !== LIKED) {
    hero.style.setProperty("--hero", `hsl(${hueOf(playlist)} 45% 18%)`);
  }
  element("playlist-art").replaceChildren(art);
  element("playlist-art").disabled = playlist.id === LIKED;
}

const current = () => playlists.find(({ id }) => id === opened);

async function moveTrack(from, to) {
  const [track] = tracks.splice(from, 1);
  tracks.splice(to, 0, track);
  showRows();
  await change("move_in_playlist", { id: opened, track: track.id, to });
}

function showRows() {
  if (isDragging()) return;
  const list = element("playlist-tracks");
  const rows = tracks.map((track, index) => {
    const row = playlistRow(track, () => start("play_playlist", { id: opened, index }, track));
    row.classList.toggle("playing", track.id === view.now?.id);
    row.dataset.key = track.id;
    row.querySelector(".row-body").append(gripButton(track.title, [list], moveTrack));
    return row;
  });
  drawRows(list, rows);
  showDownload(opened, tracks);
}

/** Reads the playlist again, and leaves the page of one that is gone. */
async function load() {
  const playlist = current();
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
  element("playlist-length").textContent = seconds ? lengthOf(seconds) : "";
  element("playlist-play").hidden = tracks.length === 0;
  element("playlist-empty").hidden = tracks.length > 0;
  element("playlist-more").hidden = opened === LIKED;
  element("playlist-shuffle").setAttribute("aria-pressed", String(playlist.shuffle));
  showArt(playlist);
  showRows();
}

export function openPlaylist(id) {
  opened = id;
  tracks = [];
  element("playlist-tracks").replaceChildren();
  showDownload(id, tracks);
  showPage("playlist", id, () => openPlaylist(id));
  load();
}

function openActions() {
  element("delete-label").textContent = text("playlist.delete");
  delete element("playlist-delete").dataset.sure;
  element("playlist-unpicture").hidden = !current()?.pictured;
  showMenu(element("playlist-menu"), element("playlist-more"));
}

function choosePicture() {
  element("playlist-menu").close();
  element("playlist-file").click();
}

async function setPicture(picture) {
  await change("set_playlist_picture", { id: opened, picture });
}

async function importPicture() {
  const field = element("playlist-file");
  const [file] = field.files;
  // So that choosing the same file again is a change.
  field.value = "";
  if (!file) return;
  let picture;
  try {
    picture = await shrink(file);
  } catch {
    say(text("playlist.pictureUnreadable"), true);
    return;
  }
  await setPicture(picture);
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
  showDownload = listDownload(element("playlist-download"), {
    download: "download_playlist",
    remove: "remove_playlist_download",
  });
  element("playlist-play").addEventListener("click", () =>
    start("play_playlist", { id: opened }),
  );
  element("playlist-shuffle").addEventListener("click", () =>
    change("set_playlist_shuffle", { id: opened, on: !current().shuffle }),
  );
  element("playlist-rename").addEventListener("click", () => {
    menu.close();
    openRenaming(current());
  });
  element("playlist-more").addEventListener("click", openActions);
  element("playlist-art").addEventListener("click", choosePicture);
  element("playlist-picture").addEventListener("click", choosePicture);
  element("playlist-unpicture").addEventListener("click", () => {
    menu.close();
    setPicture(null);
  });
  element("playlist-file").addEventListener("change", importPicture);
  element("playlist-delete").addEventListener("click", remove);
  menu.addEventListener("click", (event) => {
    if (event.target === menu) menu.close();
  });
  onPlaylists(load);
  onRender(showRows);
}
