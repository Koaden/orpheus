/** The full player and the mini player: the controls of what is being played. */
import { duration, element } from "./dom.js";
import { onRender, run, say, start, view } from "./session.js";
import { text } from "./texts.js";

const { invoke } = window.__TAURI__.core;

/** Whether the listener is dragging the position, which then must not move by itself. */
let seeking = false;
/** The track the position is being chosen along, which may end meanwhile. */
let seekedTrack = null;
/** The volume last chosen, while it is being sent. */
let wantedVolume = null;

function showPosition(seconds) {
  element("seek").value = seconds;
  element("elapsed").textContent = duration(seconds);
}

function showLength(now) {
  // Null while playing a track of unknown length.
  const seconds = now ? now.seconds : 0;
  element("seek").max = seconds ?? 0;
  element("seek").disabled = !seconds;
  element("length").textContent = duration(seconds);
  if (!now) showPosition(0);
}

function show({ now, queue, following, can_skip, shuffle, repeat_one, end, volume }) {
  element("now-title").textContent = now ? now.title : text("player.nothing");
  element("now-artist").textContent = now?.artist ?? "";
  // The queue outlives a stop, and the mini player is the way back to it.
  element("mini-player").hidden = !now && queue.length === 0;
  element("mini-title").textContent = now?.title ?? text("player.nothing");
  element("mini-artist").textContent = now?.artist ?? "";
  showToggles({ shuffle, repeat_one });
  element("next-up").hidden = !following;
  element("next-title").textContent = following?.title ?? "";
  offer("pause", Boolean(now));
  offer("next", can_skip);
  element("end").value = end;
  element("volume-control").hidden = volume === null;
  if (volume !== null && wantedVolume === null) element("volume").value = volume;
  showLength(now);
}

/** Hidden in place, so the buttons around it do not move. */
function offer(action, available) {
  for (const button of document.querySelectorAll(`.icon-button[data-action="${action}"]`)) {
    button.classList.toggle("unavailable", !available);
  }
}

function showToggles(pressed) {
  for (const toggle of document.querySelectorAll("[data-toggle]")) {
    toggle.setAttribute("aria-pressed", String(pressed[toggle.dataset.toggle]));
  }
}

/** One question at a time: the next one waits for the answer. */
async function followPosition() {
  if (view.now && !document.hidden) {
    const seconds = await invoke("position");
    // Unknown while the track loads.
    if (!seeking) showPosition(seconds ?? 0);
  }
  setTimeout(followPosition, 500);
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
    say(String(error), true);
  } finally {
    wantedVolume = null;
  }
}

function listenToSeek() {
  const bar = element("seek");
  ["pointerdown", "keydown"].forEach((name) =>
    bar.addEventListener(name, () => (seekedTrack = view.now?.id)),
  );
  bar.addEventListener("input", () => {
    seeking = true;
    element("elapsed").textContent = duration(Number(bar.value));
  });
  // A drag that ends where it began changes nothing: releasing has to be enough.
  ["pointerup", "pointercancel"].forEach((name) =>
    bar.addEventListener(name, () => (seeking = false)),
  );
  bar.addEventListener("change", async () => {
    seeking = true;
    const track = seekedTrack ?? view.now?.id;
    seekedTrack = null;
    await run("seek", { track, seconds: Number(bar.value) });
    seeking = false;
  });
}

const actions = {
  previous: () => start("previous"),
  pause: () => run("toggle_pause"),
  next: async () => {
    const { answer } = await start("next");
    if (answer === false) say(text("queue.over"));
  },
  stop: () => run("stop"),
};

function listenToButtons() {
  for (const button of document.querySelectorAll("[data-action]")) {
    button.addEventListener("click", actions[button.dataset.action]);
  }
  for (const toggle of document.querySelectorAll("[data-toggle]")) {
    toggle.addEventListener("click", () => {
      const on = toggle.getAttribute("aria-pressed") !== "true";
      run(`set_${toggle.dataset.toggle}`, { on });
    });
  }
}

export function openPlayer() {
  element("open-player").addEventListener("click", () => element("player").showModal());
  element("volume").addEventListener("input", sendVolume);
  element("end").addEventListener("change", (event) =>
    run("set_end_of_queue", { end: event.target.value }),
  );
  listenToButtons();
  listenToSeek();
  onRender(show);
  followPosition();
}
