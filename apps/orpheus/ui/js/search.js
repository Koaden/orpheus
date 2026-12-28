import { element } from "./dom.js";
import { onRender, run } from "./session.js";
import { text } from "./texts.js";
import { resultRow } from "./tracks.js";

function show({ results, now }) {
  const rows = results.map((track, index) => {
    const row = resultRow(track, index);
    row.classList.toggle("playing", track.id === now?.id);
    return row;
  });
  element("results").replaceChildren(...rows);
  element("results-heading").hidden = results.length === 0;
  element("empty").hidden = results.length > 0;
}

export function openSearch() {
  element("search").addEventListener("submit", (event) => {
    event.preventDefault();
    const query = element("query").value.trim();
    if (!query) return;
    element("query").blur();
    run("search", { query }, text("search.waiting"));
  });
  onRender(show);
}
