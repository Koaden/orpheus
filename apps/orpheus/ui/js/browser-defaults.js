/** What a web page does by itself and an app does not: its menu, its shortcuts, its drags. */

// Print, save, find, open, source, downloads, history and reload.
const WITH_CONTROL = ["p", "s", "f", "g", "o", "u", "j", "h", "r"];
// Find again, reload, caret browsing.
const ALONE = ["F3", "F5", "F7"];

/** AltGr reads as Control and Alt together, and types characters. */
export function isBrowserShortcut({ key, ctrlKey, metaKey, altKey }) {
  if (ALONE.includes(key)) return true;
  return (ctrlKey || metaKey) && !altKey && WITH_CONTROL.includes(key.toLowerCase());
}

export function dropBrowserDefaults() {
  for (const name of ["contextmenu", "dragstart"]) {
    addEventListener(name, (event) => event.preventDefault());
  }
  addEventListener("keydown", (event) => {
    if (isBrowserShortcut(event)) event.preventDefault();
  });
}
