import { element } from "./dom.js";
import { onRender, run } from "./session.js";
import { text } from "./texts.js";
import { resultRow } from "./tracks.js";

function show({ results }) {
  element("results").replaceChildren(...results.map(resultRow));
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
