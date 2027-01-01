import { openAlbumPage } from "./album.js";
import { openArtistPage } from "./artist.js";
import { dropBrowserDefaults } from "./browser-defaults.js";
import { listenToConfirmation } from "./confirm.js";
import { openDevices } from "./devices.js";
import { desktop, element } from "./dom.js";
import { followDownloads } from "./downloads.js";
import { closeOnSwipeDown } from "./drag.js";
import { openHandover } from "./handover.js";
import { openHome } from "./home.js";
import { drawIcons } from "./icons.js";
import { openLibrary } from "./library.js";
import { openLyrics } from "./lyrics.js";
import { turnLongLines } from "./marquee.js";
import { listenToMenu } from "./menu.js";
import { openMixPage } from "./mix.js";
import { followNetwork } from "./network.js";
import { listenToPicker } from "./picker.js";
import { openPlayer } from "./player.js";
import { openPlaylistPage } from "./playlist.js";
import { reloadPlaylists } from "./playlists.js";
import { openQueue } from "./queue.js";
import { openRecents } from "./recents.js";
import { listenToSaveButtons } from "./save.js";
import { openScrolling } from "./scrolling.js";
import { openSearch } from "./search.js";
import { follow } from "./session.js";
import { openSettings } from "./settings.js";
import { openSidebar } from "./sidebar.js";
import { openSuggestions } from "./suggestions.js";
import { back, openTabs } from "./tabs.js";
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

dropBrowserDefaults();
translate(document);
drawIcons(document);
turnLongLines();
openSidebar();
openScrolling();
openRecents();
openTabs();
openHome();
openSuggestions();
openSearch();
listenToMenu();
listenToPicker();
listenToConfirmation();
listenToSaveButtons();
followDownloads();
openLibrary();
openPlaylistPage();
openArtistPage();
openAlbumPage();
openMixPage();
openPlayer();
openQueue();
openLyrics();
openDevices();
openHandover();
openSettings();
followNetwork();
follow().then(reloadPlaylists);

// Android's back button, forwarded by the activity.
window.closeTopScreen = () => {
  const top = [...document.querySelectorAll("dialog[open]")].pop();
  if (!top) return back();
  top.close();
  return true;
};
