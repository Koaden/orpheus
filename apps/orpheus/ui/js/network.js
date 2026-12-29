/** Offline, only what is on the device can be played: the screens and Rust are told. */
import { run, say } from "./session.js";
import { text } from "./texts.js";

function tell() {
  const online = navigator.onLine;
  document.body.classList.toggle("offline", !online);
  if (!online) say(text("network.offline"));
  return run("set_online", { online });
}

export function followNetwork() {
  addEventListener("online", tell);
  addEventListener("offline", tell);
  return tell();
}
