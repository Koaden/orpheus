/** Where the pages take their computer layout, as in `desktop.css`. */
export const desktop = matchMedia("(min-width: 800px) and (pointer: fine)");

export const element = (id) => document.getElementById(id);

export function duration(seconds) {
  if (seconds === null) return "";
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}
