/** The covers drawn for the mixes of the genres. */
import { coverImage } from "./cover.js";
import { text } from "./texts.js";

const GENRE = "genre:";
const BARS = 4;

export const genreOf = (key) => (key?.startsWith(GENRE) ? key.slice(GENRE.length) : null);

export function mixArt(key, cover) {
  const genre = genreOf(key);
  return genre ? genreArt(genre) : coverImage(cover);
}

export function genreArt(name) {
  const art = part("cover mix-art");
  art.style.setProperty("--hue", genreHue(name));
  const bars = part("mix-bars");
  bars.append(...Array.from({ length: BARS }, () => part("mix-bar")));
  art.append(part("mix-label", text("mix.label")), bars, part("mix-genre", name));
  return art;
}

export function genreHue(name) {
  return [...name].reduce((hue, letter) => (hue * 31 + letter.codePointAt(0)) % 360, 0);
}

function part(className, words = "") {
  const element = document.createElement("span");
  element.className = className;
  element.textContent = words;
  return element;
}
