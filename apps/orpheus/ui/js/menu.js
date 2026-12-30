import { artistPageOf } from "./artist-pages.js";
import { showCover } from "./cover.js";
import { creditsOf } from "./credits.js";
import { desktop, element } from "./dom.js";
import { isBusy, isKept, toggleDownload } from "./downloads.js";
import { icon } from "./icons.js";
import { goToAlbum, goToArtist } from "./links.js";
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

/** One entry per artist of the track who has a page. */
function artistEntries(track) {
  const credits = creditsOf(track);
  return credits.flatMap(({ name, artist_id }) => {
    const page = { artist_id, cover: track.cover };
    if (!artistPageOf(page)) return [];
    const entry = document.createElement("button");
    const label = document.createElement("span");
    entry.type = "button";
    entry.className = "menu-action";
    label.textContent =
      credits.length > 1 ? text("track.artistNamed", { name }) : text("track.artist");
    entry.append(icon("user"), label);
    entry.addEventListener("click", () => goToArtist(page));
    return [entry];
  });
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
  element("menu-artists").replaceChildren(...artistEntries(track));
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
  element("menu-album").addEventListener("click", () => {
    goToAlbum(chosen);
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
