/** The lyrics of the current track: the card under the player, and the screen showing all of them. */
import { closeOnEscape, desktop, element } from "./dom.js";
import { onPlayback } from "./player.js";
import { onRender, run, view } from "./session.js";
import { onPage } from "./tabs.js";
import { text } from "./texts.js";

const { invoke } = window.__TAURI__.core;

const SKELETON_LINES = 3;
const SCROLL_KEYS = ["ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End"];
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");

/** What was answered about a track, or why nothing was. Nothing until it is looked at. */
let shown = { id: null, lyrics: null };
/** The line being sung. */
let sung = null;
/** Whether the full lyrics move with the song, until the listener scrolls them. */
let following = true;

const card = () => element("lyrics-lines-card");
const full = () => element("lyrics-lines");

/** On a computer, the bar has to know whether there are any to offer them. */
const isWanted = () => desktop.matches || element("lyrics").open || element("player").open;

async function load() {
  const id = view.now?.id;
  if (!id || id === shown.id || !isWanted()) return;
  const asked = { id, lyrics: { kind: "loading" } };
  shown = asked;
  draw();
  try {
    asked.lyrics = await invoke("lyrics", { track: id });
  } catch (error) {
    console.error(error?.detail ?? error);
    asked.lyrics = { kind: navigator.onLine ? "failed" : "offline" };
  }
  if (shown === asked) draw();
}

function forget() {
  shown = { id: null, lyrics: null };
  draw();
}

/** What could not be loaded is asked for again. */
function retry() {
  if (["failed", "offline"].includes(shown.lyrics?.kind)) forget();
  load();
}

function paragraph(className, content) {
  const node = document.createElement("p");
  node.className = className;
  node.textContent = content;
  return node;
}

function lyricLine({ milliseconds, text: words }) {
  const row = document.createElement("button");
  row.type = "button";
  row.className = "lyric-line";
  row.textContent = words || "♪";
  row.addEventListener("click", () => {
    follow();
    run("seek", { track: shown.id, milliseconds });
  });
  return row;
}

function skeleton() {
  const bar = document.createElement("div");
  bar.className = "lyrics-skeleton";
  return bar;
}

function stanza(words) {
  const node = paragraph("lyrics-stanza", "");
  node.append(
    ...words.split("\n").map((line) => {
      const row = document.createElement("span");
      row.textContent = line;
      return row;
    }),
  );
  return node;
}

function content(lyrics) {
  const messages = {
    none: "lyrics.none",
    instrumental: "lyrics.instrumental",
    offline: "lyrics.offline",
    failed: "error.lyrics",
  };
  switch (lyrics?.kind) {
    case undefined:
      return [];
    case "loading":
      return Array.from({ length: SKELETON_LINES }, skeleton);
    case "synced":
      return lyrics.lines.map(lyricLine);
    case "plain":
      return [
        paragraph("lyrics-notice", text("lyrics.unsynced")),
        ...lyrics.text.split(/\n\s*\n/).map(stanza),
      ];
    default:
      return [paragraph("lyrics-message", text(messages[lyrics.kind]))];
  }
}

/** The button of the bar: there for a track with lyrics, and for as long as they are open. */
function offer() {
  const open = element("lyrics").open;
  const kind = shown.lyrics?.kind;
  // While they are looked for, it stays as it was.
  if (!open && view.now && (!kind || kind === "loading")) return;
  // After a failure nothing is known: opening them asks again.
  element("open-lyrics").hidden = !open && !["synced", "plain", "failed", "offline"].includes(kind);
}

function draw() {
  const kind = shown.lyrics?.kind;
  element("lyrics-card").hidden = !kind;
  offer();
  element("expand-lyrics").hidden = kind !== "synced" && kind !== "plain";
  sung = null;
  follow();
  for (const list of [card(), full()]) {
    list.dataset.kind = kind ?? "";
    list.setAttribute("aria-busy", String(kind === "loading"));
    list.replaceChildren(...content(shown.lyrics));
    list.scrollTop = 0;
  }
}

/** Brings the line being sung a third of the way down. */
function scrollToSung(list) {
  if (shown.lyrics?.kind !== "synced" || (list === full() && !following)) return;
  const row = list.children[sung];
  list.scrollTo({
    top: row ? row.offsetTop - list.clientHeight / 3 : 0,
    behavior: reducedMotion.matches ? "auto" : "smooth",
  });
}

function mark(line) {
  sung = line;
  for (const list of [card(), full()]) {
    list.querySelector("[aria-current]")?.removeAttribute("aria-current");
    list.children[line]?.setAttribute("aria-current", "true");
    scrollToSung(list);
  }
}

function follow() {
  following = true;
  element("lyrics-follow").hidden = true;
  scrollToSung(full());
}

function stopFollowing() {
  if (shown.lyrics?.kind !== "synced") return;
  following = false;
  element("lyrics-follow").hidden = false;
}

function listenToScrolling() {
  const list = full();
  list.addEventListener("wheel", stopFollowing, { passive: true });
  list.addEventListener("touchmove", stopFollowing, { passive: true });
  list.addEventListener("keydown", (event) => {
    if (SCROLL_KEYS.includes(event.key)) stopFollowing();
  });
  // The scroll bar is the list itself, a line is not.
  list.addEventListener("pointerdown", (event) => {
    if (event.target === list) stopFollowing();
  });
}

function show({ now }) {
  element("lyrics-title").textContent = now?.title ?? "";
  element("lyrics-artist").textContent = now?.artist ?? "";
  if (!now) {
    element("lyrics").close();
    element("open-lyrics").hidden = true;
  }
  if (shown.id && shown.id !== now?.id) forget();
  load();
}

function opened() {
  retry();
  // Where to scroll is only known once the screen is laid out.
  requestAnimationFrame(() => {
    follow();
    scrollToSung(card());
  });
}

/** A screen over the player, or on a computer the place of the page. */
function toggle() {
  const screen = element("lyrics");
  if (screen.open) return screen.close();
  if (desktop.matches) {
    screen.show();
    element("open-lyrics").setAttribute("aria-pressed", "true");
  } else {
    screen.showModal();
  }
  opened();
}

export function openLyrics() {
  element("open-lyrics").addEventListener("click", toggle);
  element("expand-lyrics").addEventListener("click", toggle);
  element("open-player").addEventListener("click", opened);
  element("lyrics-follow").addEventListener("click", follow);
  element("lyrics").addEventListener("close", () => {
    element("open-lyrics").removeAttribute("aria-pressed");
    offer();
  });
  closeOnEscape("lyrics");
  addEventListener("online", retry);
  onPage(() => {
    if (desktop.matches) element("lyrics").close();
  });
  listenToScrolling();
  onPlayback(({ line }) => {
    if (shown.id === view.now?.id && line !== sung) mark(line);
  });
  onRender(show);
}
