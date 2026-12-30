/** The names under a title, each leading to its own page when there are several. */
import { artistPageOf } from "./artist-pages.js";

/** Who made the track, one by one, or as the single name the source gave. */
export function creditsOf({ artist, artist_id, credits }) {
  return credits?.length > 1 ? credits : [{ name: artist, artist_id }];
}

/**
 * `name` makes the element of one artist, which is a link when they have a page. A
 * click calls `open`, unless it has none or `follows` says no.
 */
export function creditNames(track, name, open, follows = () => true) {
  return creditsOf(track).flatMap((credit, index) => {
    const page = { artist_id: credit.artist_id, cover: track.cover };
    const element = name(Boolean(artistPageOf(page)));
    element.textContent = credit.name;
    if (credit.artist_id) {
      // Becomes a link later when the answer is not known yet.
      element.dataset.artistName = credit.artist_id;
      element.classList.toggle("artist-link", Boolean(artistPageOf(page)));
      element.addEventListener("click", (event) => {
        if (!follows() || !artistPageOf(page)) return;
        event.stopPropagation();
        open(page);
      });
    }
    return index ? [", ", element] : [element];
  });
}
