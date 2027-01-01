/** The question asked before something that cannot be undone. */
import { element } from "./dom.js";
import { text } from "./texts.js";

let remove;

export function askBeforeRemoving({ title, detail, action }, confirmed) {
  element("confirm-removal").textContent = action ?? text("confirm.remove");
  element("removal-title").textContent = title;
  element("removal-detail").textContent = detail;
  remove = confirmed;
  element("removal").showModal();
}

export function listenToConfirmation() {
  element("confirm-removal").addEventListener("click", () => {
    element("removal").close();
    remove();
  });
}
