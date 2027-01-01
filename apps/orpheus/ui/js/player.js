/** The full player and the mini player: the controls of what is being played. */
import { showCover, showLargeCover, tintOf } from "./cover.js";
import { creditNames } from "./credits.js";
import { duration, element } from "./dom.js";
import { icon } from "./icons.js";
import { goToAlbum, goToArtist } from "./links.js";
import { openMenu } from "./menu.js";
import { paintSave } from "./save.js";
import { refuseScrolls } from "./scrub.js";
import { onRender, run, say, sayError, start, view } from "./session.js";
import { text } from "./texts.js";

const { invoke } = window.__TAURI__.core;

const REPEAT_AFTER = { off: "all", all: "one", one: "off" };

/** Whether the listener is dragging the position, which then must not move by itself. */
let seeking = false;
/** The track the position is being chosen along, which may end meanwhile. */
let seekedTrack = null;
/** The volume last chosen, while it is being sent. */
let wantedVolume = null;
/** What the play button offers: resuming when paused, pausing otherwise. */
let paused = false;
let toggles = 0;
let shownTrack = null;

const playbackListeners = [];

/** Told where the track stands, each time it is asked. */
export function onPlayback(listener) {
  playbackListeners.push(listener);
}

/** The bars of the player and of the lyrics, which show the same position. */
const seekBars = () => document.querySelectorAll("[data-seek]");

/** The filled part of the bars, and the line of the mini player. */
function paintProgress() {
  const { value, max } = element("seek");
  const played = Number(max) ? value / max : 0;
  for (const bar of [...seekBars(), element("mini-elapsed")]) {
    bar.style.setProperty("--played", played);
  }
}

function showTimes(kind, seconds) {
  for (const time of document.querySelectorAll(`[data-${kind}]`)) {
    time.textContent = duration(seconds);
  }
}

function paintVolume() {
  const bar = element("volume");
  bar.style.setProperty("--level", bar.value / bar.max);
}

/** The player takes the colour of the cover, or none. */
function paintTint(color) {
  const root = document.documentElement.style;
  if (color) root.setProperty("--color-tint", color);
  else root.removeProperty("--color-tint");
}

function showPosition(seconds) {
  for (const bar of seekBars()) bar.value = seconds;
  showTimes("elapsed", seconds);
  paintProgress();
}

export const isPlaying = () => Boolean(view.now) && !paused;

function showPaused(next) {
  if (next === paused) return;
  paused = next;
  const label = text(paused ? "player.play" : "player.pause");
  for (const button of document.querySelectorAll('[data-action="pause"]')) {
    button.replaceChildren(icon(paused ? "play" : "pause"));
    button.setAttribute("aria-label", label);
  }
}

function showLength(now) {
  // Null while playing a track of unknown length.
  const seconds = now ? now.seconds : 0;
  for (const bar of seekBars()) {
    bar.max = seconds ?? 0;
    bar.disabled = !seconds;
  }
  showTimes("length", seconds);
  if (now) paintProgress();
  else showPosition(0);
}

function showSource(source) {
  element("source").style.visibility = source ? "" : "hidden";
  if (!source) return;
  const downloads = source.kind === "downloads";
  const kinds = {
    search: "player.fromSearch",
    playlist: "player.fromPlaylist",
    artist: "player.fromArtist",
    album: "player.fromAlbum",
    mix: "player.fromMix",
  };
  element("source-kind").textContent = text(kinds[source.kind] ?? "player.from");
  element("source-name").textContent = downloads
    ? text("library.downloads")
    : (source.name ?? text("playlist.liked"));
}

/** The title to come, and who plays it. */
function showFollowing(following) {
  const artist = document.createElement("span");
  artist.className = "next-artist";
  artist.textContent = following?.artist ?? "";
  element("next-title").replaceChildren(following?.title ?? "", artist);
}

function show({ now, queue, following, can_skip, shuffle, repeat, source, volume }) {
  for (const button of document.querySelectorAll("[data-save]")) {
    button.classList.toggle("unavailable", !now);
    paintSave(button, now);
  }
  // Kept in place while empty, so the header does not change height.
  showSource(source);
  showLink("now-title", now ? now.title : text("player.nothing"), now?.album, "track.album");
  showArtists(now);
  // The queue outlives a stop, and the mini player is the way back to it.
  const idle = !now && queue.length === 0;
  element("mini-player").hidden = idle;
  // The bar at the bottom of a computer.
  element("player").hidden = idle;
  element("mini-title").textContent = now?.title ?? text("player.nothing");
  element("mini-artist").textContent = now?.artist ?? "";
  showCover(element("mini-cover"), now?.cover);
  showLargeCover(element("now-cover"), now?.cover);
  if (!now?.cover) paintTint(null);
  // A track starts playing: the last one may have been left paused.
  if (now?.id !== shownTrack) {
    showPaused(false);
    showPosition(0);
  }
  shownTrack = now?.id;
  showShuffle(shuffle);
  showRepeat(repeat);
  element("next-up").hidden = !following;
  showFollowing(following);
  element("player-more").hidden = !now;
  offer("pause", Boolean(now));
  offer("next", can_skip);
  element("volume-control").hidden = volume === null;
  if (volume !== null && wantedVolume === null) {
    element("volume").value = volume;
    paintVolume();
  }
  showLength(now);
}

/** A name of the player, which leads somewhere when the catalog knows where. */
function showLink(id, name, target, hint) {
  const link = element(id);
  link.textContent = name;
  link.disabled = !target;
  link.title = target ? text(hint) : "";
}

/** The artists the line shows, so that it is not drawn again under the pointer. */
let shownArtists = "";

function showArtists(track) {
  const shown = JSON.stringify([track?.artist, track?.credits, track?.artist_id]);
  if (shown === shownArtists) return;
  shownArtists = shown;
  const name = () => {
    const link = document.createElement("button");
    link.type = "button";
    link.className = "link inline";
    link.title = text("track.artist");
    return link;
  };
  element("now-artist").replaceChildren(...(track ? creditNames(track, name, goToArtist) : []));
}

/** Hidden in place, so the buttons around it do not move. */
function offer(action, available) {
  for (const button of document.querySelectorAll(`.icon-button[data-action="${action}"]`)) {
    button.classList.toggle("unavailable", !available);
  }
}

function showShuffle(on) {
  for (const toggle of document.querySelectorAll('[data-toggle="shuffle"]')) {
    toggle.setAttribute("aria-pressed", String(on));
  }
}

function showRepeat(mode) {
  for (const toggle of document.querySelectorAll('[data-toggle="repeat"]')) {
    toggle.setAttribute("aria-pressed", String(mode !== "off"));
    toggle.setAttribute("aria-label", text(`player.repeat.${mode}`));
    toggle.replaceChildren(icon(mode === "one" ? "repeat-one" : "repeat"));
  }
}

/** One question at a time: the next one waits for the answer. */
async function followPlayback() {
  let wait = 500;
  if (view.now && !document.hidden) {
    const asked = toggles;
    const playback = await invoke("playback");
    // Both are unknown while the track loads.
    if (!seeking) showPosition(Math.floor((playback.milliseconds ?? 0) / 1000));
    // An answer sent before the last press would undo it.
    if (asked === toggles) showPaused(playback.paused ?? paused);
    for (const listener of playbackListeners) listener(playback);
    // A line of lyrics has to light up as it is sung.
    if (playback.line !== null) wait = 250;
  }
  setTimeout(followPlayback, wait);
}

/** One volume at a time, else an older one could be applied last. */
async function sendVolume(event) {
  const sending = wantedVolume !== null;
  wantedVolume = Number(event.target.value);
  if (sending) return;
  try {
    let sent = null;
    while (sent !== wantedVolume) {
      sent = wantedVolume;
      await invoke("set_volume", { percent: sent });
    }
  } catch (error) {
    sayError(error);
  } finally {
    wantedVolume = null;
  }
}

function listenToSeek(bar) {
  const scrolledOver = refuseScrolls(bar, (seconds) => {
    seeking = false;
    for (const other of seekBars()) other.value = seconds;
    showTimes("elapsed", Number(seconds));
    paintProgress();
  });
  for (const name of ["pointerdown", "keydown"]) {
    bar.addEventListener(name, () => (seekedTrack = view.now?.id));
  }
  bar.addEventListener("input", () => {
    if (scrolledOver()) return;
    seeking = true;
    for (const other of seekBars()) other.value = bar.value;
    showTimes("elapsed", Number(bar.value));
    paintProgress();
  });
  // A drag that ends where it began changes nothing: releasing has to be enough.
  for (const name of ["pointerup", "pointercancel"]) {
    bar.addEventListener(name, () => (seeking = false));
  }
  bar.addEventListener("change", async () => {
    if (scrolledOver()) return;
    seeking = true;
    const track = seekedTrack ?? view.now?.id;
    seekedTrack = null;
    await run("seek", { track, milliseconds: Number(bar.value) * 1000 });
    seeking = false;
  });
}

const actions = {
  previous: () => start("previous"),
  pause: () => {
    // The keyboard reaches the button while a track is still starting.
    if (document.body.classList.contains("loading")) return;
    // Shown at once: what the player says follows.
    toggles += 1;
    showPaused(!paused);
    // What was left at the last launch has its stream to find before it plays.
    return paused ? run("toggle_pause") : start("toggle_pause");
  },
  next: async () => {
    const { answer } = await start("next");
    if (answer === false) say(text("queue.over"));
  },
};

function listenToButtons() {
  for (const button of document.querySelectorAll("[data-action]")) {
    button.addEventListener("click", actions[button.dataset.action]);
  }
  for (const toggle of document.querySelectorAll('[data-toggle="shuffle"]')) {
    toggle.addEventListener("click", () => run("set_shuffle", { on: !view.shuffle }));
  }
  for (const toggle of document.querySelectorAll('[data-toggle="repeat"]')) {
    toggle.addEventListener("click", () => run("set_repeat", { mode: REPEAT_AFTER[view.repeat] }));
  }
}

export function openPlayer() {
  // Shown from the first answer, with the mini player.
  element("player").hidden = true;
  element("open-player").addEventListener("click", () => element("player").showModal());
  element("now-cover").addEventListener("load", ({ target }) => paintTint(tintOf(target)));
  element("volume").addEventListener("input", paintVolume);
  element("volume").addEventListener("input", sendVolume);
  element("now-title").addEventListener("click", () => goToAlbum(view.now));
  element("player-more").addEventListener("click", ({ currentTarget }) =>
    openMenu(view.now, currentTarget),
  );
  listenToButtons();
  seekBars().forEach(listenToSeek);
  onRender(show);
  followPlayback();
}
