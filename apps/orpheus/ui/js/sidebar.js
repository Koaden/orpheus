/** The navigation of a computer, which folds into a rail of icons. */
import { element } from "./dom.js";
import { icon } from "./icons.js";
import { text } from "./texts.js";

const KEY = "sidebar-folded";

function show(folded) {
  const toggle = element("toggle-sidebar");
  document.body.classList.toggle("folded", folded);
  toggle.replaceChildren(icon(folded ? "panel-left-open" : "panel-left-close"));
  toggle.setAttribute("aria-label", text(folded ? "nav.expand" : "nav.collapse"));
}

export function openSidebar() {
  element("toggle-sidebar").addEventListener("click", () => {
    const folded = !document.body.classList.contains("folded");
    localStorage.setItem(KEY, String(folded));
    show(folded);
  });
  show(localStorage.getItem(KEY) === "true");
}
