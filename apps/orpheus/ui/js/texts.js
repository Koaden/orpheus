/** The texts of the interface, in the language chosen on this device. */
import en from "./texts-en.js";
import fr from "./texts-fr.js";

const KEY = "language";
const catalogs = { en, fr };

export const systemLanguage = navigator.language.startsWith("fr") ? "fr" : "en";
/** Empty when the system decides. */
export const chosenLanguage = localStorage.getItem(KEY) ?? "";
export const language = chosenLanguage || systemLanguage;

/** Read when the page loads, so the caller reloads it. */
export function chooseLanguage(choice) {
  if (choice) localStorage.setItem(KEY, choice);
  else localStorage.removeItem(KEY);
}

export function text(key, values = {}) {
  return catalogs[language][key].replace(/\{(\w+)\}/g, (_, name) => values[name]);
}

/** Fills the texts the page asks for in its `data-` attributes. */
export function translate(root) {
  document.documentElement.lang = language;
  for (const node of root.querySelectorAll("[data-text]")) {
    node.textContent = text(node.dataset.text);
  }
  for (const node of root.querySelectorAll("[data-label]")) {
    node.setAttribute("aria-label", text(node.dataset.label));
  }
  for (const node of root.querySelectorAll("[data-placeholder]")) {
    node.placeholder = text(node.dataset.placeholder);
  }
}
