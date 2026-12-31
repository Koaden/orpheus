/** Artists and albums as rows and cards, which lead to their page. */
import { openAlbum } from "./album.js";
import { openArtist } from "./artist.js";
import { coverImage } from "./cover.js";
import { icon } from "./icons.js";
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

export function artistEntry({ id, name, cover }) {
  const picture = coverImage(cover);
  picture.classList.add("round");
  return row(picture, name, text("artist.kind"), () => openArtist(id));
}

export function albumEntry({ id, title, artist, kind, cover }) {
  const detail = [kind, artist].filter(Boolean).join(" · ");
  return row(coverImage(cover), title, detail, () => openAlbum(id));
}

export function albumShortcut({ id, title, cover }) {
  return entry("shortcut", coverImage(cover), title, "", () => openAlbum(id));
}

export function ownAlbumCard({ id, title, artist, cover }) {
  return entry("card", coverImage(cover), title, artist, () => openAlbum(id));
}

export function albumCard(album) {
  const { id, title, cover } = album;
  return entry("card", coverImage(cover), title, albumDetail(album), () => openAlbum(id));
}
