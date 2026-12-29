/** A page read from the catalog, which takes a moment: an artist or an album. */
import { rememberArtistPage } from "./artist-pages.js";
import { sayError } from "./session.js";
import { back, isShown, showPage } from "./tabs.js";

const { invoke } = window.__TAURI__.core;

/** `name` is both the page and the command that reads it. */
export function catalogPage(name, draw) {
  const section = document.querySelector(`section[data-page="${name}"]`);
  let wanted = null;
  let drawn = null;

  async function load(id) {
    wanted = id;
    section.classList.toggle("pending", drawn?.id !== id);
    let content;
    try {
      content = await invoke(name, { id });
    } catch (error) {
      sayError(error);
      if (String(error).includes("no artist page")) rememberArtistPage(id, false);
      if (isShown(name, id) && drawn?.id !== id) back();
      return;
    }
    // Another one was asked for meanwhile.
    if (wanted !== id) return;
    drawn = { id, content };
    section.classList.remove("pending");
    draw(content);
  }

  return {
    open(id) {
      showPage(name, id, () => load(id));
      load(id);
    },
    /** What is on the page, unless it is loading something else. */
    shown: () => (drawn?.id === wanted ? drawn : null),
  };
}
