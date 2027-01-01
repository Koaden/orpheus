/** Taking the listening from a paired device, or giving it to one. */
import { duration, element } from "./dom.js";
import { icon } from "./icons.js";
import { listenedOn, movesTo } from "./listening.js";
import { showMenu } from "./menu.js";
import { isPlaying } from "./player.js";
import { run, view } from "./session.js";
import { text } from "./texts.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

let offer = null;

const nameOf = (kind) => text(`devices.${kind}`);

function show() {
  const banner = element("handover");
  banner.hidden = !offer;
  if (!offer) return;
  const { kind, title, position } = offer;
  element("handover-icon").replaceChildren(icon(kind));
  element("handover-title").textContent = text("handover.playingOn", {
    device: nameOf(kind),
  });
  element("handover-track").textContent = `${title} · ${duration(position)}`;
}

function propose(proposed) {
  offer = proposed;
  show();
}

/** The one this device is, then the paired ones. */
function row({ name, about, kind, current, away, choose }) {
  const entry = document.createElement("li");
  const button = document.createElement("button");
  const names = document.createElement("span");
  const title = document.createElement("span");
  const detail = document.createElement("small");
  button.type = "button";
  button.className = "target";
  button.classList.toggle("current", current);
  button.classList.toggle("away", away);
  button.disabled = away;
  names.className = "track-names";
  title.textContent = name;
  detail.textContent = about;
  names.append(title, detail);
  button.append(icon(kind), names);
  if (current) button.append(icon("circle-check"));
  if (choose) button.addEventListener("click", choose);
  entry.append(button);
  return entry;
}

function ownRow(current, choose) {
  const phone = !matchMedia("(pointer: fine)").matches;
  return row({
    name: text(phone ? "handover.thisPhone" : "handover.thisComputer"),
    about: isPlaying() ? text("handover.playingHere") : "",
    kind: phone ? "phone" : "computer",
    current: current === null,
    away: false,
    choose: () => choose(null),
  });
}

function otherRow({ id, kind, reached, playing }, current, choose) {
  const state = playing ? "handover.playing" : "handover.available";
  return row({
    name: nameOf(kind),
    about: text(reached ? state : "handover.away"),
    kind,
    current: current === id,
    away: !reached,
    choose: () => choose(id),
  });
}

async function moveTo(target, current) {
  element("listen-on").close();
  for (const [command, args] of movesTo(target, { current, somethingHere: Boolean(view.now) })) {
    const { failed } = await run(command, args);
    if (failed) return;
  }
}

async function listTargets() {
  const around = await invoke("devices_around");
  const current = listenedOn(isPlaying(), around);
  const choose = (target) => moveTo(target, current);
  const others = around.map((device) => otherRow(device, current, choose));
  element("targets").replaceChildren(ownRow(current, choose), ...others);
}

/** Nowhere to listen on until a device is paired. */
async function showButton() {
  const paired = await invoke("devices");
  element("open-devices").hidden = paired.length === 0;
}

/** What is already known shows at once, then what the devices answer now. */
async function openTargets({ currentTarget }) {
  await listTargets();
  showMenu(element("listen-on"), currentTarget);
  // A device that does not answer is then shown out of reach.
  await invoke("sync_now").catch((error) => console.warn(error?.detail ?? error));
  await listTargets();
}

export function openHandover() {
  const sheet = element("listen-on");
  element("open-devices").addEventListener("click", openTargets);
  element("handover-take").addEventListener("click", () => run("listen_here", { id: offer.id }));
  sheet.addEventListener("click", (event) => {
    if (event.target === sheet) sheet.close();
  });
  listen("offer", ({ payload }) => {
    propose(payload);
    if (sheet.open) listTargets();
  });
  invoke("offer").then(propose);
  listen("devices", showButton);
  showButton();
}
