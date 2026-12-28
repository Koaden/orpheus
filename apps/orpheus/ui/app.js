const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const element = (id) => document.getElementById(id);
const tabs = document.querySelectorAll("[data-tab]");

let view = { results: [], queue: [], position: 0, now: null };
/** Whether the listener is dragging the position, which then must not move by itself. */
let seeking = false;
/** The track the position is being chosen along, which may end meanwhile. */
let seekedTrack = null;
/** The volume last chosen, while it is being sent. */
let wantedVolume = null;

function duration(seconds) {
  if (seconds === null) return "";
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}

function button(label, description, action) {
  const created = document.createElement("button");
  created.type = "button";
  created.textContent = label;
  created.setAttribute("aria-label", description);
  created.addEventListener("click", action);
  return created;
}

function description(track, tag) {
  const created = document.createElement(tag);
  const title = document.createElement("span");
  const details = document.createElement("small");
  created.className = "track";
  title.textContent = track.title;
  details.textContent = [track.artist, duration(track.seconds)].filter(Boolean).join(" · ");
  created.append(title, details);
  return created;
}

function resultRow(track, index) {
  const row = document.createElement("li");
  const play = description(track, "button");
  play.type = "button";
  play.addEventListener("click", () => start("play", { index }));
  row.append(
    play,
    button("▶≡", "Lire les résultats à partir d'ici", () => start("play_from", { index })),
    button("+", "Ajouter à la file", () => add(index)),
  );
  return row;
}

function queueRow(track, index) {
  const row = document.createElement("li");
  if (index === view.position) row.className = "current";
  row.append(description(track, "div"));
  return row;
}

function render(next) {
  view = next;
  element("results").replaceChildren(...view.results.map(resultRow));
  element("queue").replaceChildren(...view.queue.map(queueRow));
  element("now").textContent = view.now
    ? `${view.now.title} · ${view.now.artist}`
    : "Rien en lecture";
  element("shuffle").setAttribute("aria-pressed", String(view.shuffle));
  element("repeat").setAttribute("aria-pressed", String(view.repeat_one));
  element("end").value = view.end;
  element("volume-control").hidden = view.volume === null;
  if (view.volume !== null && wantedVolume === null) element("volume").value = view.volume;
  showLength();
  showEmpty();
}

function showPosition(seconds) {
  element("seek").value = seconds;
  element("elapsed").textContent = duration(seconds);
}

function showLength() {
  // Null while playing a track of unknown length.
  const seconds = view.now ? view.now.seconds : 0;
  element("seek").max = seconds ?? 0;
  element("seek").disabled = !seconds;
  element("length").textContent = duration(seconds);
  if (!view.now) showPosition(0);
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

function selectedTab() {
  return document.querySelector('[data-tab][aria-pressed="true"]').dataset.tab;
}

function showEmpty() {
  const tab = selectedTab();
  element("empty").hidden = view[tab].length > 0;
  element("empty").textContent =
    tab === "results" ? "Cherche un titre pour commencer." : "La file est vide.";
}

function say(text, isError = false) {
  const message = element("message");
  message.textContent = text;
  message.className = isError ? "error" : "";
  message.hidden = text === "";
}

/** Runs a command, then shows where things stand, even after a failure. */
async function run(command, args, waiting = "") {
  say(waiting);
  try {
    const answer = await invoke(command, args);
    say("");
    return { answer };
  } catch (error) {
    say(String(error), true);
    return { failed: true };
  } finally {
    render(await invoke("state"));
  }
}

function start(command, args) {
  return run(command, args, "Chargement…");
}

async function add(index) {
  const { failed } = await run("add", { index });
  if (!failed) say("Ajouté à la file");
}

element("search").addEventListener("submit", (event) => {
  event.preventDefault();
  const query = element("query").value.trim();
  if (!query) return;
  element("query").blur();
  select("results");
  run("search", { query }, "Recherche…");
});

function select(name) {
  tabs.forEach((tab) => tab.setAttribute("aria-pressed", String(tab.dataset.tab === name)));
  element("results").hidden = name !== "results";
  element("queue").hidden = name !== "queue";
  showEmpty();
}

tabs.forEach((tab) =>
  tab.addEventListener("click", async () => {
    select(tab.dataset.tab);
    render(await invoke("state"));
  }),
);

element("previous").addEventListener("click", () => start("previous"));
element("pause").addEventListener("click", () => run("toggle_pause"));
element("next").addEventListener("click", async () => {
  const { answer } = await start("next");
  if (answer === false) say("Fin de la file");
});
element("stop").addEventListener("click", () => run("stop"));

function toggle(id, command) {
  element(id).addEventListener("click", () => {
    const on = element(id).getAttribute("aria-pressed") !== "true";
    run(command, { on });
  });
}

["pointerdown", "keydown"].forEach((name) =>
  element("seek").addEventListener(name, () => (seekedTrack = view.now?.id)),
);
element("seek").addEventListener("input", (event) => {
  seeking = true;
  element("elapsed").textContent = duration(Number(event.target.value));
});
// A drag that ends where it began changes nothing: releasing has to be enough.
["pointerup", "pointercancel"].forEach((name) =>
  element("seek").addEventListener(name, () => (seeking = false)),
);
element("seek").addEventListener("change", async (event) => {
  seeking = true;
  const track = seekedTrack ?? view.now?.id;
  seekedTrack = null;
  await run("seek", { track, seconds: Number(event.target.value) });
  seeking = false;
});
/** One volume at a time, else an older one could be applied last. */
element("volume").addEventListener("input", async (event) => {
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
});

toggle("shuffle", "set_shuffle");
toggle("repeat", "set_repeat_one");
element("end").addEventListener("change", (event) =>
  run("set_end_of_queue", { end: event.target.value }),
);

listen("changed", ({ payload }) => {
  if (payload.now && payload.now.title !== view.now?.title) say("");
  render(payload);
});
listen("problem", ({ payload }) => say(payload, true));
invoke("state").then(render);
followPosition();
