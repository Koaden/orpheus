/** The settings: the language, the room the downloads take, and what the app is. */
import { askBeforeRemoving } from "./confirm.js";
import { element } from "./dom.js";
import { showDownloaded } from "./library.js";
import { sizeOf } from "./playlists.js";
import { run, say, sayError } from "./session.js";
import { back, isShown, onPage, showPage } from "./tabs.js";
import { chooseLanguage, chosenLanguage, language, systemLanguage, text } from "./texts.js";

const { invoke } = window.__TAURI__.core;
const { getVersion } = window.__TAURI__.app;
const { listen } = window.__TAURI__.event;

/** Set across the reload a change of language takes, to come back here. */
const COME_BACK = "settings-shown";
/** Each in its own words, so that it is found whatever the language shown. */
const NAMES = { en: "English", fr: "Français" };

/** Downloads move one by one: the room they take is asked once they settle. */
const SETTLE_MS = 200;

let downloaded = 0;
let settling;

function roomOf(bytes) {
  const [unit, size, digits] = bytes < 1e9 ? ["megabyte", 1e6, 0] : ["gigabyte", 1e9, 1];
  const format = { style: "unit", unit, maximumFractionDigits: digits };
  return new Intl.NumberFormat(language, format).format(bytes / size);
}

async function showStorage() {
  try {
    const [tracks, bytes] = await Promise.all([invoke("downloads"), invoke("downloads_size")]);
    downloaded = tracks.length;
    element("downloads-size").textContent = `${sizeOf(downloaded)}, ${roomOf(bytes)}`;
    element("remove-downloads").hidden = downloaded === 0;
  } catch (error) {
    sayError(error);
  }
}

function followDownloads() {
  clearTimeout(settling);
  settling = setTimeout(() => {
    if (isShown("settings")) showStorage();
  }, SETTLE_MS);
}

function askRemoval() {
  const question = {
    title: text("settings.removeAllSure"),
    detail: text("settings.removeAllDetail", { size: sizeOf(downloaded) }),
  };
  askBeforeRemoving(question, removeDownloads);
}

async function removeDownloads() {
  const { failed } = await run("remove_all_downloads");
  if (!failed) say(text("settings.removeAllDone"));
  await showStorage();
}

function openLanguages() {
  element("system-language").textContent = NAMES[systemLanguage];
  for (const choice of document.querySelectorAll('[name="language"]')) {
    choice.checked = choice.value === chosenLanguage;
    choice.addEventListener("change", () => {
      chooseLanguage(choice.value);
      sessionStorage.setItem(COME_BACK, "true");
      location.reload();
    });
  }
}

export function openSettings() {
  element("open-settings").addEventListener("click", () => showPage("settings"));
  element("settings-back").addEventListener("click", back);
  element("remove-downloads").addEventListener("click", askRemoval);
  element("show-downloads").addEventListener("click", showDownloaded);
  element("source-code").addEventListener("click", () => run("open_source_code"));
  openLanguages();
  listen("changed", followDownloads);
  getVersion().then((version) => (element("version").textContent = version));
  onPage(() => {
    if (isShown("settings")) showStorage();
  });
  if (sessionStorage.getItem(COME_BACK)) {
    sessionStorage.removeItem(COME_BACK);
    showPage("settings");
  }
}
