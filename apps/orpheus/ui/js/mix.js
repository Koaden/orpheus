/** The page of one mix: what is in it, before playing any of it. */
import { catalogPage } from "./catalog-page.js";
import { collapsing } from "./collapse.js";
import { askBeforeRemoving } from "./confirm.js";
import { tintFrom } from "./cover.js";
import { element } from "./dom.js";
import { genreHue, genreOf, mixArt } from "./genre-art.js";
import { change, lengthOf, nameOf, onPlaylists, playlists, sizeOf } from "./playlists.js";
import { paintMark } from "./save.js";
import { onRender, say, start, view } from "./session.js";
import { back } from "./tabs.js";
import { text } from "./texts.js";
import { playlistRow } from "./tracks.js";

let page;

export const openMix = (id) => page.open(id);

const nameOfMix = (name) => text("mix.name", { name });

/** The playlist this mix was kept as, if it was. */
const keptAs = (id) => playlists.find((playlist) => playlist.mix === id);

function forget(playlist) {
  const question = {
    title: text("playlist.deleteSure"),
    detail: text("playlist.deleteDetail", { name: nameOf(playlist) }),
  };
  askBeforeRemoving(question, () => change("delete_playlist", { id: playlist.id }));
}

/** Keeps the mix as a playlist, or removes the one it was kept as. */
async function toggleKept() {
  const shown = page.shown();
  if (!shown) return;
  const kept = keptAs(shown.id);
  if (kept) return forget(kept);
  const name = nameOfMix(shown.content.name);
  const { failed } = await change("keep_mix", { id: shown.id, name });
  if (!failed) say(text("mix.kept"));
}

function follow() {
  const shown = page.shown();
  if (!shown) return;
  const kept = Boolean(keptAs(shown.id));
  paintMark(element("mix-keep"), kept, text(kept ? "mix.forget" : "mix.keep"));
  element("mix-keep").hidden = !kept && shown.content.tracks.length === 0;
  [...element("mix-tracks").children].forEach((row, index) => {
    row.classList.toggle("playing", shown.content.tracks[index].id === view.now?.id);
  });
}

function draw({ id, name, cover, seconds, tracks }) {
  const hero = element("mix-hero");
  const genre = genreOf(id);
  tintFrom(hero, genre ? null : cover);
  if (genre) hero.style.setProperty("--hero", `hsl(${genreHue(genre)} 45% 18%)`);
  element("mix-art").replaceChildren(mixArt(id, cover));
  element("mix-title").textContent = nameOfMix(name);
  element("mix-about").textContent = [sizeOf(tracks.length), seconds ? lengthOf(seconds) : ""]
    .filter(Boolean)
    .join(" · ");
  element("mix-tracks").replaceChildren(
    ...tracks.map((track) =>
      playlistRow(track, () => start("play_mix", { id, track: track.id }, track)),
    ),
  );
  element("mix-play").hidden = tracks.length === 0;
  follow();
}

export function openMixPage() {
  page = catalogPage("mix", draw);
  element("mix-back").addEventListener("click", back);
  element("mix-play").addEventListener("click", () => {
    const shown = page.shown();
    if (shown) start("play_mix", { id: shown.id });
  });
  element("mix-keep").addEventListener("click", toggleKept);
  onRender(follow);
  onPlaylists(follow);
  collapsing(element("mix-hero"));
}
