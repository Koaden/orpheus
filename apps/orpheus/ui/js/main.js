import { closeOnSwipeDown } from "./drag.js";
import { desktop, element } from "./dom.js";
import { drawIcons } from "./icons.js";
import { listenToMenu } from "./menu.js";
import { openPlayer } from "./player.js";
import { openQueue } from "./queue.js";
import { openSearch } from "./search.js";
import { follow } from "./session.js";
import { openSidebar } from "./sidebar.js";
import { translate } from "./texts.js";

for (const close of document.querySelectorAll("[data-close]")) {
  close.addEventListener("click", () => close.closest("dialog").close());
}

for (const screen of document.querySelectorAll(".screen")) closeOnSwipeDown(screen);
element("tab-search").addEventListener("click", () => element("query").focus());

// A screen of one layout means nothing in the other.
desktop.addEventListener("change", () => {
  for (const open of document.querySelectorAll("dialog[open]")) open.close();
});

translate(document);
drawIcons(document);
openSidebar();
openSearch();
listenToMenu();
openPlayer();
openQueue();
follow();

// Android's back button, forwarded by the activity.
window.closeTopScreen = () => {
  const top = [...document.querySelectorAll("dialog[open]")].pop();
  top?.close();
  return Boolean(top);
};
