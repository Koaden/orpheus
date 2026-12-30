import { openAlbum } from "./album.js";
import { openArtist } from "./artist.js";
import { showCover } from "./cover.js";
import { desktop, element } from "./dom.js";
import { isBusy, isKept, toggleDownload } from "./downloads.js";
import { openPicker } from "./picker.js";
import { run, say } from "./session.js";
import { text } from "./texts.js";

let chosen = null;

/** Under the button that opened it, or above when the window ends there. */
function place(menu, anchor) {
  const { top, bottom, right } = anchor.getBoundingClientRect();
  const below = bottom + menu.offsetHeight <= innerHeight;
  menu.style.top = `${below ? bottom : top - menu.offsetHeight}px`;
  menu.style.left = `${right - menu.offsetWidth}px`;
}

/** The actions on one track: a sheet, or on a computer a popover by its button. */
export function openMenu(track, anchor) {
  chosen = track;
  showCover(element("menu-cover"), track.cover);
  element("menu-title").textContent = track.title;
  element("menu-artist").textContent = track.artist;
  const busy = isBusy(track.id);
  const action = isKept(track.id) ? "download.remove" : "download.add";
  element("menu-download-label").textContent = text(busy ? "download.busy" : action);
  element("menu-download").disabled = busy;
  element("menu-artist-page").hidden = !track.artist_id;
  element("menu-album").hidden = !track.album;
  showMenu(element("track-menu"), anchor);
}

/** A sheet, or on a computer a popover by the button that opened it. */
export function showMenu(menu, anchor) {
  menu.removeAttribute("style");
  menu.showModal();
  if (desktop.matches) place(menu, anchor);
}

export async function addToQueue(track) {
  const { failed } = await run("add_track", { track: track.id });
  if (!failed) say(text("queue.added"));
}

export function listenToMenu() {
  const menu = element("track-menu");
  element("menu-add").addEventListener("click", () => {
    menu.close();
    addToQueue(chosen);
  });
  element("menu-playlist").addEventListener("click", () => {
    menu.close();
    openPicker(chosen);
  });
  element("menu-artist-page").addEventListener("click", () => {
    menu.close();
    openArtist(chosen.artist_id);
  });
  element("menu-album").addEventListener("click", () => {
    menu.close();
    openAlbum(chosen.album);
  });
  element("menu-download").addEventListener("click", () => {
    menu.close();
    toggleDownload(chosen);
  });
  // The sheet is filled by its body, so a click on the dialog itself is on the backdrop.
  menu.addEventListener("click", (event) => {
    if (event.target === menu) menu.close();
  });
}
