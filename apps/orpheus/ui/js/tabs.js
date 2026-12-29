/** The pages the tab bar leads to, and those reached from them. */
const START = "home";
/** A page without a tab of its own lights the one it belongs to. */
const TAB_OF = { playlist: "library" };

let shown = START;
let before = START;

export function showPage(name) {
  if (name !== shown) before = shown;
  shown = name;
  for (const part of document.querySelectorAll("[data-page]")) {
    part.hidden = part.dataset.page !== name;
  }
  for (const tab of document.querySelectorAll("[data-tab]")) {
    if (tab.dataset.tab === (TAB_OF[name] ?? name)) tab.setAttribute("aria-current", "page");
    else tab.removeAttribute("aria-current");
  }
}

/** Goes back one step, and says whether there was anywhere to go back from. */
export function back() {
  if (shown === START) return false;
  showPage(shown in TAB_OF ? before : START);
  return true;
}

export function openTabs() {
  for (const tab of document.querySelectorAll("[data-tab]")) {
    tab.addEventListener("click", () => showPage(tab.dataset.tab));
  }
  showPage(START);
}
