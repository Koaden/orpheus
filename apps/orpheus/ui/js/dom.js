/** Where the pages take their computer layout, as in `desktop.css`. */
export const desktop = matchMedia("(min-width: 800px) and (pointer: fine)");

export const element = (id) => document.getElementById(id);

/** For a panel of the computer layout: only a modal dialog closes by itself on Escape. */
export function closeOnEscape(id) {
  addEventListener("keydown", (event) => {
    const menuOpen = document.querySelector("dialog:modal");
    if (event.key === "Escape" && desktop.matches && !menuOpen) element(id).close();
  });
}

export function duration(seconds) {
  if (seconds === null) return "";
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}
