/** What the first page offers from what was listened to: mixes and albums. */
import { element } from "./dom.js";
import { mixCard, ownAlbumCard } from "./entries.js";
import { sayError } from "./session.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

async function fill(command, rail, heading, card) {
  let offered;
  try {
    offered = await invoke(command);
  } catch (error) {
    sayError(error);
    return;
  }
  element(rail).replaceChildren(...offered.map(card));
  element(heading).hidden = offered.length === 0;
}

function load() {
  fill("suggested_mixes", "home-mixes", "mixes-heading", mixCard);
  fill("suggested_albums", "home-suggested", "suggested-heading", ownAlbumCard);
}

export function openSuggestions() {
  listen("history", load);
  listen("suggestions", load);
  load();
}
