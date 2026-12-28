/** The controls of what is being played. */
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

function show({ now, shuffle, repeat_one, end, volume }) {
  element("now-title").textContent = now ? now.title : text("player.nothing");
  element("now-artist").textContent = now?.artist ?? "";
  element("shuffle").setAttribute("aria-pressed", String(shuffle));
  element("repeat").setAttribute("aria-pressed", String(repeat_one));
  element("end").value = end;
  element("volume-control").hidden = volume === null;
  if (volume !== null && wantedVolume === null) element("volume").value = volume;
  showLength(now);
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

function toggle(id, command) {
  element(id).addEventListener("click", () => {
    const on = element(id).getAttribute("aria-pressed") !== "true";
    run(command, { on });
  });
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

export function openPlayer() {
  element("previous").addEventListener("click", () => start("previous"));
  element("pause").addEventListener("click", () => run("toggle_pause"));
  element("next").addEventListener("click", async () => {
    const { answer } = await start("next");
    if (answer === false) say(text("queue.over"));
  });
  element("stop").addEventListener("click", () => run("stop"));
  element("volume").addEventListener("input", sendVolume);
  element("end").addEventListener("change", (event) =>
    run("set_end_of_queue", { end: event.target.value }),
  );
  toggle("shuffle", "set_shuffle");
  toggle("repeat", "set_repeat_one");
  listenToSeek();
  onRender(show);
  followPosition();
}
