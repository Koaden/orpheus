/** The first page: what was listened to lately. */
import { element } from "./dom.js";
import { onRender, say, view } from "./session.js";
import { recentCard } from "./tracks.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

let recent = [];

function markPlaying({ now }) {
  [...element("recent").children].forEach((row, index) => {
    row.classList.toggle("playing", recent[index].id === now?.id);
  });
}

async function load() {
  try {
    recent = await invoke("history");
  } catch (error) {
    say(String(error), true);
    return;
  }
  element("recent").replaceChildren(...recent.map(recentCard));
  element("recent-heading").hidden = recent.length === 0;
  element("recent-empty").hidden = recent.length > 0;
  markPlaying(view);
}

export function openHome() {
  onRender(markPlaying);
  listen("history", load);
  load();
}
