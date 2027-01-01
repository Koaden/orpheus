/** The devices section of the settings: pairing, and what was synced when. */
import { askBeforeRemoving } from "./confirm.js";
import { element } from "./dom.js";
import { icon } from "./icons.js";
import { reloadPlaylists } from "./playlists.js";
import { run, say, sayError } from "./session.js";
import { isShown, onPage } from "./tabs.js";
import { language, text } from "./texts.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

/** The code on screen: an earlier one which expires says nothing. */
let shownCode;

export function syncedAgo(synced, now) {
  if (synced === null) return text("devices.never");
  const minutes = Math.floor((now - synced) / 60);
  if (minutes < 1) return text("devices.justSynced");
  const ago = new Intl.RelativeTimeFormat(language, { numeric: "auto" });
  const [count, unit] =
    minutes < 60
      ? [minutes, "minute"]
      : minutes < 1440
        ? [Math.floor(minutes / 60), "hour"]
        : [Math.floor(minutes / 1440), "day"];
  return text("devices.synced", { when: ago.format(-count, unit) });
}

export function statusOf(reached, synced, now) {
  const state = text(reached ? "handover.available" : "handover.away");
  const last = syncedAgo(synced, now);
  return `${state} · ${last.charAt(0).toLocaleLowerCase(language)}${last.slice(1)}`;
}

function rowOf({ id, kind, synced }, reached) {
  const row = document.createElement("li");
  row.className = "setting";

  const names = document.createElement("span");
  names.textContent = text(`devices.${kind}`);
  const status = document.createElement("small");
  status.textContent = statusOf(reached, synced, Date.now() / 1000);
  names.append(status);

  const unpair = document.createElement("button");
  unpair.type = "button";
  unpair.className = "icon-button unpair";
  unpair.setAttribute("aria-label", text("devices.unpair"));
  unpair.append(icon("trash"));
  unpair.addEventListener("click", () => askUnpairing(id, kind));

  row.append(icon(kind), names, unpair);
  return row;
}

async function load() {
  let devices;
  let around;
  try {
    [devices, around] = await Promise.all([invoke("devices"), invoke("devices_around")]);
  } catch (error) {
    sayError(error);
    return;
  }
  const reached = new Set(around.filter((device) => device.reached).map(({ id }) => id));
  element("devices").replaceChildren(
    ...devices.map((device) => rowOf(device, reached.has(device.id))),
  );
}

/** What is already known shows at once, then what the devices answer now. */
async function openSection() {
  await load();
  await invoke("sync_now").catch((error) => console.warn(error?.detail ?? error));
  await load();
}

function askUnpairing(id, kind) {
  const question = {
    title: text(`devices.unpairSure.${kind}`),
    detail: text("devices.unpairDetail"),
    action: text("devices.unpair"),
  };
  askBeforeRemoving(question, async () => {
    await run("forget_device", { id });
    await load();
  });
}

async function paired(dialog) {
  element(dialog).close();
  say(text("devices.paired"));
  await load();
}

async function showCode() {
  const code = await invoke("pairing_code");
  shownCode = code;
  element("pairing-code").textContent = `${code.slice(0, 3)} ${code.slice(3)}`;
  element("show-pairing").showModal();
  try {
    await invoke("offer_pairing", { code });
    await paired("show-pairing");
  } catch (error) {
    if (shownCode !== code || !element("show-pairing").open) return;
    element("show-pairing").close();
    sayError(error);
  }
}

function tellPairingError(message) {
  element("pairing-error").textContent = message ?? "";
  element("pairing-error").hidden = !message;
  element("typed-code").setAttribute("aria-invalid", String(Boolean(message)));
}

function enterCodeInstead() {
  shownCode = undefined;
  element("show-pairing").close();
  element("typed-code").value = "";
  tellPairingError();
  element("join-pairing").showModal();
}

async function typeCode(event) {
  event.preventDefault();
  const submit = element("pair");
  submit.disabled = true;
  tellPairingError();
  try {
    await invoke("join_pairing", { code: element("typed-code").value });
    await paired("join-pairing");
  } catch (error) {
    console.error(error?.detail ?? error);
    const refused = error?.code === "pairingRefused";
    tellPairingError(text(refused ? "devices.wrongCode" : `error.${error?.code ?? "other"}`));
  } finally {
    submit.disabled = false;
  }
}

export function openDevices() {
  element("pair-device").addEventListener("click", showCode);
  element("type-instead").addEventListener("click", enterCodeInstead);
  // A code no longer on screen must pair no more, however the dialog was left.
  element("show-pairing").addEventListener("close", () => {
    invoke("cancel_pairing").catch(sayError);
  });
  element("typed-code").addEventListener("input", () => tellPairingError());
  element("pairing-form").addEventListener("submit", typeCode);
  listen("devices", load);
  // What another device did is in the library, not yet on screen.
  listen("synced", reloadPlaylists);
  onPage(() => {
    if (isShown("settings")) openSection();
  });
}
