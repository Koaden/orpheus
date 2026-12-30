import { element } from "./dom.js";
import { onRender, run } from "./session.js";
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

let pending = 0;

export function openSearch() {
  element("search").addEventListener("submit", async (event) => {
    event.preventDefault();
    const query = element("query").value.trim();
    if (!query) return;
    element("query").blur();
    const field = element("search");
    pending += 1;
    field.classList.add("searching");
    await run("search", { query });
    pending -= 1;
    field.classList.toggle("searching", pending > 0);
  });
  onRender(show);
}
