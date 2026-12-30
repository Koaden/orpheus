import { element } from "./dom.js";
import { drawIcons } from "./icons.js";
import { openPlayer } from "./player.js";
import { follow, onRender, refresh, run, view } from "./session.js";
import { text, translate } from "./texts.js";
import { queueRow, resultRow } from "./tracks.js";

const tabs = document.querySelectorAll("[data-tab]");

function selectedTab() {
  return document.querySelector('[data-tab][aria-pressed="true"]').dataset.tab;
}

function showEmpty() {
  const tab = selectedTab();
  element("empty").hidden = view[tab].length > 0;
  element("empty").textContent = text(tab === "results" ? "search.empty" : "queue.empty");
}

function showLists({ results, queue, position }) {
  element("results").replaceChildren(...results.map(resultRow));
  element("queue").replaceChildren(
    ...queue.map((track, index) => queueRow(track, index === position)),
  );
  showEmpty();
}

function select(name) {
  tabs.forEach((tab) => tab.setAttribute("aria-pressed", String(tab.dataset.tab === name)));
  element("results").hidden = name !== "results";
  element("queue").hidden = name !== "queue";
  showEmpty();
}

tabs.forEach((tab) =>
  tab.addEventListener("click", () => {
    select(tab.dataset.tab);
    refresh();
  }),
);

element("search").addEventListener("submit", (event) => {
  event.preventDefault();
  const query = element("query").value.trim();
  if (!query) return;
  element("query").blur();
  select("results");
  run("search", { query }, text("search.waiting"));
});

translate(document);
drawIcons(document);
onRender(showLists);
openPlayer();
follow();
