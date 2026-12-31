/** The page of one album. */
import { openArtist } from "./artist.js";
import { catalogPage } from "./catalog-page.js";
import { collapsing } from "./collapse.js";
import { showCover, tintFrom } from "./cover.js";
import { element } from "./dom.js";
import { listDownload } from "./downloads.js";
import { albumDetail } from "./entries.js";
import { lengthOf, sizeOf } from "./playlists.js";
import { paintMark } from "./save.js";
import { onRender, run, start, view } from "./session.js";
import { back } from "./tabs.js";
import { text } from "./texts.js";
import { numberedRow } from "./tracks.js";

let page;
let showDownload;

export const openAlbum = (id) => page.open(id);

const isSaved = (id) => view.kept_albums?.includes(id) ?? false;

function follow() {
  const shown = page.shown();
  if (!shown) return;
  const saved = isSaved(shown.id);
  paintMark(element("album-save"), saved, text(saved ? "album.remove" : "album.save"));
  [...element("album-tracks").children].forEach((row, index) => {
    row.classList.toggle("playing", shown.content.tracks[index].id === view.now?.id);
  });
  showDownload(shown.id, shown.content.tracks);
}

function draw({ album, artist_id, seconds, tracks }) {
  tintFrom(element("album-hero"), album.cover);
  showCover(element("album-art"), album.cover);
  element("album-title").textContent = album.title;
  element("album-artist").textContent = album.artist;
  element("album-artist").disabled = !artist_id;
  element("album-artist").dataset.artist = artist_id ?? "";
  element("album-about").textContent = [
    albumDetail(album),
    sizeOf(tracks.length),
    seconds ? lengthOf(seconds) : "",
  ]
    .filter(Boolean)
    .join(" · ");
  element("album-tracks").replaceChildren(
    ...tracks.map((track, index) =>
      numberedRow(track, index + 1, () => start("play_album", { id: album.id, index }, track)),
    ),
  );
  element("album-play").hidden = tracks.length === 0;
  follow();
}

export function openAlbumPage() {
  page = catalogPage("album", draw);
  showDownload = listDownload(element("album-download"), {
    download: "download_album",
    remove: "remove_album_download",
  });
  element("album-back").addEventListener("click", back);
  element("album-artist").addEventListener("click", (event) =>
    openArtist(event.currentTarget.dataset.artist),
  );
  element("album-play").addEventListener("click", () => {
    const shown = page.shown();
    if (shown) start("play_album", { id: shown.id, index: 0 });
  });
  element("album-save").addEventListener("click", () => {
    const shown = page.shown();
    if (shown) run("set_album_saved", { id: shown.id, saved: !isSaved(shown.id) });
  });
  onRender(follow);
  collapsing(element("album-hero"));
}
