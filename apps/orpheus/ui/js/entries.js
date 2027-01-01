/** Artists and albums as rows and cards, which lead to their page. */
import { openAlbum } from "./album.js";
import { openArtist } from "./artist.js";
import { coverImage } from "./cover.js";
import { mixArt } from "./genre-art.js";
import { icon } from "./icons.js";
import { openMix } from "./mix.js";
import { text } from "./texts.js";

export const albumDetail = ({ kind, year }) => [kind, year].filter(Boolean).join(" · ");

function entry(className, cover, title, detail, open) {
  const item = document.createElement("li");
  const button = document.createElement("button");
  const names = document.createElement("span");
  const heading = document.createElement("span");
  const small = document.createElement("small");
  button.type = "button";
  button.className = className;
  names.className = "track-names";
  heading.textContent = title;
  names.append(heading);
  if (detail) {
    small.textContent = detail;
    names.append(small);
  }
  button.append(cover, names);
  button.addEventListener("click", open);
  item.append(button);
  return item;
}

function row(cover, title, detail, open) {
  const item = entry("track", cover, title, detail, open);
  const mark = icon("chevron-right");
  mark.classList.add("row-mark");
  item.firstChild.append(mark);
  item.className = "release";
  return item;
}

function portrait(cover) {
  const picture = coverImage(cover);
  picture.classList.add("round");
  return picture;
}

const byArtist = ({ kind, artist }) => [kind, artist].filter(Boolean).join(" · ");

export function artistEntry({ id, name, cover }, open = () => openArtist(id)) {
  return row(portrait(cover), name, text("artist.kind"), open);
}

export function albumEntry(album, open = () => openAlbum(album.id)) {
  return row(coverImage(album.cover), album.title, byArtist(album), open);
}

export function artistCard({ name, cover }, open) {
  return entry("card", portrait(cover), name, text("artist.kind"), open);
}

export function foundAlbumCard(album, open) {
  return entry("card", coverImage(album.cover), album.title, byArtist(album), open);
}

export function albumShortcut({ id, title, cover }) {
  return entry("shortcut", coverImage(cover), title, "", () => openAlbum(id));
}

export function ownAlbumCard({ id, title, artist, cover }) {
  return entry("card", coverImage(cover), title, artist, () => openAlbum(id));
}

export function mixCard({ id, name, cover }) {
  const open = () => openMix(id);
  return entry("card", mixArt(id, cover), text("mix.name", { name }), "", open);
}

export function albumCard(album) {
  const { id, title, cover } = album;
  return entry("card", coverImage(cover), title, albumDetail(album), () => openAlbum(id));
}
