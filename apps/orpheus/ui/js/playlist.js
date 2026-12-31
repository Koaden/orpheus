/** The page of one playlist. */
import { collapsing } from "./collapse.js";
import { askBeforeRemoving } from "./confirm.js";
import { tintOf } from "./cover.js";
import { desktop, element } from "./dom.js";
import { listDownload } from "./downloads.js";
import { showMenu } from "./menu.js";
import { openRenaming } from "./picker.js";
import { shrink } from "./picture.js";
import {
  artOf,
  change,
  hueOf,
  lengthOf,
  nameOf,
  onPlaylists,
  pictureOf,
  playlists,
  sizeOf,
} from "./playlists.js";
import { drawRows, isDragging, movable } from "./reorder.js";
import { onRender, say, sayError, start, view } from "./session.js";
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
  hero.classList.toggle("liked", playlist.liked);
  if (picture) {
    // A picture that was replaced while loading must not colour the page.
    picture.addEventListener("load", () => {
      if (picture.isConnected) hero.style.setProperty("--hero", tintOf(picture));
    });
  } else if (!playlist.liked) {
    hero.style.setProperty("--hero", `hsl(${hueOf(playlist)} 45% 18%)`);
  }
  element("playlist-art").replaceChildren(art);
  element("playlist-art").disabled = playlist.liked;
}

const current = () => playlists.find(({ id }) => id === opened);

async function moveTrack(from, to) {
  const [track] = tracks.splice(from, 1);
  tracks.splice(to, 0, track);
  showRows();
  await change("move_in_playlist", { id: opened, track: track.id, to });
}

/** Gone from the page at once, then from the playlist. */
async function takeOut(track) {
  tracks = tracks.filter(({ id }) => id !== track.id);
  showRows();
  await change("set_in_playlist", { id: opened, track: track.id, held: false });
}

function showRows() {
  if (isDragging()) return;
  const list = element("playlist-tracks");
  const rows = tracks.map((track, index) => {
    const play = () => start("play_playlist", { id: opened, index }, track);
    const row = playlistRow(track, play, () => takeOut(track));
    row.classList.toggle("playing", track.id === view.now?.id);
    row.dataset.key = track.id;
    movable(row, [list], moveTrack);
    return row;
  });
  drawRows(list, rows);
  showDownload(opened, tracks);
}

/** What is known of a playlist before its tracks are read. */
function showHead(playlist) {
  element("playlist-name").textContent = nameOf(playlist);
  element("playlist-more").hidden = playlist.liked;
  element("playlist-shuffle").setAttribute("aria-pressed", String(playlist.shuffle));
  showArt(playlist);
}

/** Reads the playlist again, and leaves the page of one that is gone. */
async function load() {
  const playlist = current();
  if (!playlist) return;
  const id = opened;
  const list = element("playlist-tracks");
  let read;
  try {
    read = await invoke("playlist", { id });
  } catch (error) {
    sayError(error);
    list.classList.remove("pending");
    return;
  }
  // Another one was opened meanwhile.
  if (id !== opened) return;
  list.classList.remove("pending");
  tracks = read;
  const seconds = tracks.reduce((sum, track) => sum + (track.seconds ?? 0), 0);
  element("playlist-about").textContent = [
    text("playlist.kind", { size: sizeOf(tracks.length) }),
    seconds ? lengthOf(seconds) : "",
  ]
    .filter(Boolean)
    .join(" · ");
  element("playlist-play").hidden = tracks.length === 0;
  element("playlist-empty").hidden = tracks.length > 0;
  showHead(playlist);
  showRows();
}

export function openPlaylist(id) {
  opened = id;
  tracks = [];
  const list = element("playlist-tracks");
  list.replaceChildren();
  list.classList.add("pending");
  element("playlist-about").textContent = "";
  element("playlist-empty").hidden = true;
  const playlist = current();
  if (playlist) showHead(playlist);
  showDownload(id, tracks);
  showPage("playlist", id, () => openPlaylist(id));
  load();
}

/** A mouse finds every action in one place, a thumb the menu in its corner. */
function placeMore() {
  element(desktop.matches ? "playlist-actions" : "playlist-bar").append(element("playlist-more"));
}

function openActions() {
  const playlist = current();
  element("playlist-menu-art").replaceChildren(artOf(playlist));
  element("playlist-menu-name").textContent = nameOf(playlist);
  element("playlist-menu-size").textContent = text("playlist.kind", {
    size: sizeOf(tracks.length),
  });
  element("playlist-unpicture").hidden = !playlist.pictured;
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

function askToDelete() {
  element("playlist-menu").close();
  const id = opened;
  const question = {
    title: text("playlist.deleteSure"),
    detail: text("playlist.deleteDetail", { name: nameOf(current()) }),
  };
  askBeforeRemoving(question, async () => {
    const { failed } = await change("delete_playlist", { id });
    if (!failed) back();
  });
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
  element("playlist-play").addEventListener("click", () => start("play_playlist", { id: opened }));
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
  element("playlist-delete").addEventListener("click", askToDelete);
  desktop.addEventListener("change", placeMore);
  placeMore();
  collapsing(element("playlist-hero"));
  menu.addEventListener("click", (event) => {
    if (event.target === menu) menu.close();
  });
  onPlaylists(load);
  onRender(showRows);
}
