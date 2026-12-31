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

/** The menu of a text field only cuts, copies and pastes. */
export function keepsItsMenu(target) {
  return target.matches?.("input[type='search'], input:not([type]), textarea") ?? false;
}

export function dropBrowserDefaults() {
  addEventListener("contextmenu", (event) => {
    if (!keepsItsMenu(event.target)) event.preventDefault();
  });
  addEventListener("dragstart", (event) => event.preventDefault());
  addEventListener("keydown", (event) => {
    if (isBrowserShortcut(event)) event.preventDefault();
  });
}
