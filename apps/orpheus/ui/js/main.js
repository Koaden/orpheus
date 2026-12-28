import { closeOnSwipeDown } from "./drag.js";
import { element } from "./dom.js";
import { drawIcons } from "./icons.js";
import { listenToMenu } from "./menu.js";
import { openPlayer } from "./player.js";
import { openQueue } from "./queue.js";
import { openSearch } from "./search.js";
import { follow } from "./session.js";
import { translate } from "./texts.js";

for (const close of document.querySelectorAll("[data-close]")) {
  close.addEventListener("click", () => close.closest("dialog").close());
}

for (const screen of document.querySelectorAll(".screen")) closeOnSwipeDown(screen);
element("tab-search").addEventListener("click", () => element("query").focus());

translate(document);
drawIcons(document);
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
