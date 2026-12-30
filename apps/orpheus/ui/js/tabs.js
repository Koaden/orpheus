/** The pages the tab bar leads to. */
const START = "home";

let shown = START;

export function showPage(name) {
  shown = name;
  for (const part of document.querySelectorAll("[data-page]")) {
    part.hidden = part.dataset.page !== name;
  }
  for (const tab of document.querySelectorAll("[data-tab]")) {
    if (tab.dataset.tab === name) tab.setAttribute("aria-current", "page");
    else tab.removeAttribute("aria-current");
  }
}

/** Goes back to the first page, and says whether there was anywhere to go back from. */
export function backToStart() {
  if (shown === START) return false;
  showPage(START);
  return true;
}

export function openTabs() {
  for (const tab of document.querySelectorAll("[data-tab]")) {
    tab.addEventListener("click", () => showPage(tab.dataset.tab));
  }
  showPage(START);
}
