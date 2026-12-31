import { desktop } from "./dom.js";

/** The pages the tab bar leads to, and those reached from them. */
const START = "home";
/** A page without a tab of its own lights the one it belongs to, and can be left. */
const TAB_OF = {
  playlist: "library",
  artist: "library",
  album: "library",
  mix: "home",
  settings: "home",
};

let current = { name: START };
/** The pages to come back to, the latest last. */
let trail = [];
const listeners = [];

/** Told each time a page is shown. */
export function onPage(listener) {
  listeners.push(listener);
}

function paint({ name }) {
  for (const listener of listeners) listener();
  for (const part of document.querySelectorAll("[data-page]")) {
    part.hidden = part.dataset.page !== name;
  }
  // Only the sidebar of a computer has room for the settings.
  const lit = name === "settings" && desktop.matches ? name : (TAB_OF[name] ?? name);
  for (const tab of document.querySelectorAll("[data-tab]")) {
    if (tab.dataset.tab === lit) tab.setAttribute("aria-current", "page");
    else tab.removeAttribute("aria-current");
  }
}

export const isShown = (name, id) => current.name === name && current.id === id;

/** `restore` fills the page again when it is come back to. */
export function showPage(name, id, restore) {
  if (!(name in TAB_OF)) trail = [];
  else if (!isShown(name, id)) trail.push(current);
  current = { name, id, restore };
  paint(current);
}

/** Goes back one step, and says whether there was anywhere to go back from. */
export function back() {
  if (current.name === START) return false;
  current = trail.pop() ?? { name: START };
  paint(current);
  current.restore?.();
  return true;
}

export function openTabs() {
  for (const tab of document.querySelectorAll("[data-tab]")) {
    tab.addEventListener("click", () => showPage(tab.dataset.tab));
  }
  desktop.addEventListener("change", () => paint(current));
  showPage(START);
}
