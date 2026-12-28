import { element } from "./dom.js";

let addToQueue = () => {};

/** The actions on one track, in a sheet at the bottom of the screen. */
export function openMenu(track, add) {
  addToQueue = add;
  element("menu-title").textContent = track.title;
  element("menu-artist").textContent = track.artist;
  element("track-menu").showModal();
}

export function listenToMenu() {
  const menu = element("track-menu");
  element("menu-add").addEventListener("click", () => {
    menu.close();
    addToQueue();
  });
  // The sheet is filled by its body, so a click on the dialog itself is on the backdrop.
  menu.addEventListener("click", (event) => {
    if (event.target === menu) menu.close();
  });
}
