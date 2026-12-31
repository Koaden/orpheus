/** The page of one artist. */
import { catalogPage } from "./catalog-page.js";
import { collapsing } from "./collapse.js";
import { coverImage, tintFrom } from "./cover.js";
import { element } from "./dom.js";
import { albumCard } from "./entries.js";
import { paintMark } from "./save.js";
import { onRender, run, start, view } from "./session.js";
import { back } from "./tabs.js";
import { text } from "./texts.js";
import { popularRow } from "./tracks.js";

let page;

export const openArtist = (id) => page.open(id);

const isFollowed = (id) => view.followed?.includes(id) ?? false;

function follow() {
  const shown = page.shown();
  if (!shown) return;
  const followed = isFollowed(shown.id);
  paintMark(
    element("artist-follow"),
    followed,
    text(followed ? "artist.unfollow" : "artist.follow"),
  );
  [...element("artist-tracks").children].forEach((row, index) => {
    row.classList.toggle("playing", shown.content.tracks[index].id === view.now?.id);
  });
}

function countedAlbums(count) {
  if (!count) return "";
  return count === 1 ? text("artist.oneAlbum") : text("artist.albumCount", { count });
}

function draw({ artist, album_count: albumCount, tracks, albums }) {
  tintFrom(element("artist-hero"), artist.cover);
  element("artist-portrait").replaceChildren(coverImage(artist.cover));
  element("artist-name").textContent = artist.name;
  element("artist-album-count").textContent = countedAlbums(albumCount);
  element("artist-tracks").replaceChildren(
    ...tracks.map((track, index) =>
      popularRow(track, () => start("play_artist", { id: artist.id, index }, track)),
    ),
  );
  element("artist-albums").replaceChildren(...albums.map(albumCard));
  element("artist-play").hidden = tracks.length === 0;
  element("artist-popular").hidden = tracks.length === 0;
  element("artist-releases").hidden = albums.length === 0;
  follow();
}

export function openArtistPage() {
  page = catalogPage("artist", draw);
  element("artist-back").addEventListener("click", back);
  element("artist-play").addEventListener("click", () => {
    const shown = page.shown();
    if (shown) start("play_artist", { id: shown.id, index: 0 });
  });
  element("artist-follow").addEventListener("click", () => {
    const shown = page.shown();
    if (shown) run("set_following", { id: shown.id, following: !isFollowed(shown.id) });
  });
  onRender(follow);
  collapsing(element("artist-hero"));
}
