/** The link with the Rust side: what it last showed, and the commands it takes. */
import { element } from "./dom.js";
import { text } from "./texts.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

export let view = { results: [], queue: [], position: 0, now: null };
const renderers = [];

export function onRender(renderer) {
  renderers.push(renderer);
}

export function render(next) {
  view = next;
  renderers.forEach((renderer) => renderer(view));
}

export async function refresh() {
  render(await invoke("state"));
}

export function say(message, isError = false) {
  // Every screen has its own: a dialog hides what is under it.
  for (const status of document.querySelectorAll(".message")) {
    status.textContent = message;
    status.classList.toggle("error", isError);
    status.hidden = message === "";
  }
}

/** Runs a command, then shows where things stand, even after a failure. */
export async function run(command, args, waiting = "") {
  say(waiting);
  try {
    const answer = await invoke(command, args);
    say("");
    return { answer };
  } catch (error) {
    say(String(error), true);
    return { failed: true };
  } finally {
    await refresh();
  }
}

/** For a command that starts a track, which takes a moment. */
export function start(command, args) {
  return run(command, args, text("player.loading"));
}

export function follow() {
  listen("changed", ({ payload }) => {
    if (payload.now && payload.now.title !== view.now?.title) say("");
    render(payload);
  });
  listen("problem", ({ payload }) => say(payload, true));
  return refresh();
}
