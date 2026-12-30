import { desktop, element } from "./dom.js";

let addToQueue = () => {};

/** Under the button that opened it, or above when the window ends there. */
function place(menu, anchor) {
  const { top, bottom, right } = anchor.getBoundingClientRect();
  const below = bottom + menu.offsetHeight <= innerHeight;
  menu.style.top = `${below ? bottom : top - menu.offsetHeight}px`;
  menu.style.left = `${right - menu.offsetWidth}px`;
}

/** The actions on one track: a sheet, or on a computer a popover by its button. */
export function openMenu(track, add, anchor) {
  addToQueue = add;
  element("menu-title").textContent = track.title;
  element("menu-artist").textContent = track.artist;
  const menu = element("track-menu");
  menu.removeAttribute("style");
  menu.showModal();
  if (desktop.matches) place(menu, anchor);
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
