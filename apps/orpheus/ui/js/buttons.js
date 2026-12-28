import { icon } from "./icons.js";

/** A button that only shows an icon, so it always carries a label. */
export function iconButton(name, label, action) {
  const created = document.createElement("button");
  created.type = "button";
  created.className = "icon-button";
  created.setAttribute("aria-label", label);
  created.append(icon(name));
  created.addEventListener("click", action);
  return created;
}
