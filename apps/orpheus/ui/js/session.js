/** The link with the Rust side: what it last showed, and the commands it takes. */
import { element } from "./dom.js";
import { text } from "./texts.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const NOTICE_MS = 2000;
const ERROR_MS = 5000;

export let view = { results: [], queue: [], position: 0, now: null };
const renderers = [];
let dismissal;
let loading = 0;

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

// A modal screen makes what is outside of it silent to screen readers.
function place(toast) {
  ([...document.querySelectorAll("dialog:modal")].pop() ?? document.body).append(toast);
  toast.showPopover();
}

/** A short notice that leaves by itself. */
export function say(message, isError = false) {
  const toast = element("toast");
  clearTimeout(dismissal);
  if (toast.matches(":popover-open")) toast.hidePopover();
  toast.classList.toggle("error", isError);
  place(toast);
  toast.textContent = message;
  dismissal = setTimeout(() => toast.hidePopover(), isError ? ERROR_MS : NOTICE_MS);
}

/** What a failure says, and the words shown instead. The first that matches. */
const FAILURES = [
  ["not on this device", "error.offline"],
  ["no artist page", "error.noArtist"],
  ["catalog unavailable", "error.catalog"],
  ["cannot get an audio stream", "error.stream"],
  ["download failed", "error.download"],
  ["audio player failed", "error.player"],
  ["a playlist needs a name", "error.blankName"],
  ["this image cannot be used", "error.picture"],
  ["is not there anymore", "error.gone"],
  ["there is no such result", "error.gone"],
];

/** A failure told in plain words, its cause kept for whoever opens the console. */
export function sayError(error) {
  console.error(error);
  const [, key] = FAILURES.find(([cause]) => String(error).includes(cause)) ?? [];
  say(text(key ?? "error.other"), true);
}

/** Runs a command, then shows where things stand, even after a failure. */
export async function run(command, args) {
  try {
    return { answer: await invoke(command, args) };
  } catch (error) {
    sayError(error);
    return { failed: true };
  } finally {
    await refresh();
  }
}

/**
 * For a command that starts a track, which takes a moment: the play buttons
 * turn meanwhile, and the track is shown at once when already known.
 */
export async function start(command, args, track) {
  if (track) render({ ...view, now: track });
  loading += 1;
  document.body.classList.add("loading");
  try {
    return await run(command, args);
  } finally {
    loading -= 1;
    document.body.classList.toggle("loading", loading > 0);
  }
}

export function follow() {
  // A notice outlives the screen it was shown on. `close` does not bubble.
  const rescue = ({ target }) => {
    const toast = element("toast");
    if (target.contains(toast) && toast.matches(":popover-open")) place(toast);
  };
  document.addEventListener("close", rescue, true);
  listen("changed", ({ payload }) => render(payload));
  listen("problem", ({ payload }) => sayError(payload));
  return refresh();
}
