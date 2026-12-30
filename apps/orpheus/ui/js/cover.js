/** The pictures of the tracks, and the colour that a screen takes from one. */

/** A dark enough colour for the muted text to stay readable on it (AA). */
const MAX_LUMINANCE = 0.045;
const SAMPLE = 16;
const PLACEHOLDER_WIDTH = 120;

export function coverImage(url) {
  const picture = document.createElement("img");
  picture.className = "cover";
  picture.alt = "";
  picture.loading = "lazy";
  prepare(picture);
  showCover(picture, url);
  return picture;
}

/** To be set before the address: the colour can only be read from a picture shared this way. */
function prepare(picture) {
  picture.crossOrigin = "anonymous";
  picture.referrerPolicy = "no-referrer";
  picture.onerror = () => picture.removeAttribute("src");
}

export function showCover(picture, url) {
  if (!url) picture.removeAttribute("src");
  else if (picture.getAttribute("src") !== url) picture.src = url;
}

/** A frame of a video exists in a larger size for most videos. */
export function showLargeCover(picture, url) {
  if (picture.dataset.cover === (url ?? "")) return;
  picture.dataset.cover = url ?? "";
  prepare(picture);
  const fallBack = () => {
    picture.onload = null;
    picture.onerror = () => picture.removeAttribute("src");
    showCover(picture, url);
  };
  picture.onerror = fallBack;
  // Where there is none, YouTube answers a small grey picture that loads all the same.
  picture.onload = () => {
    if (picture.naturalWidth <= PLACEHOLDER_WIDTH) fallBack();
  };
  showCover(picture, url?.replace("/mqdefault.jpg", "/maxresdefault.jpg"));
}

/** Gives the top of a page the colour of a picture it does not have to show. */
export function tintFrom(hero, url) {
  hero.style.removeProperty("--hero");
  hero.dataset.tint = url ?? "";
  if (!url) return;
  const picture = new Image();
  prepare(picture);
  picture.onload = () => {
    if (hero.dataset.tint === url) hero.style.setProperty("--hero", tintOf(picture));
  };
  picture.src = url;
}

/** The average colour of the middle square, the vivid pixels counting more, then darkened. */
export function tintOf(picture) {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = SAMPLE;
  const painter = canvas.getContext("2d", { willReadFrequently: true });
  const side = Math.min(picture.naturalWidth, picture.naturalHeight);
  const left = (picture.naturalWidth - side) / 2;
  const top = (picture.naturalHeight - side) / 2;
  painter.drawImage(picture, left, top, side, side, 0, 0, SAMPLE, SAMPLE);
  const { data } = painter.getImageData(0, 0, SAMPLE, SAMPLE);
  const sum = [0, 0, 0];
  let weights = 0;
  for (let at = 0; at < data.length; at += 4) {
    const pixel = [data[at], data[at + 1], data[at + 2]];
    const weight = 1 + Math.max(...pixel) - Math.min(...pixel);
    for (const [index, channel] of pixel.entries()) sum[index] += channel * weight;
    weights += weight;
  }
  return darkened(sum.map((channel) => channel / weights));
}

function linear(channel) {
  const share = channel / 255;
  return share <= 0.04045 ? share / 12.92 : ((share + 0.055) / 1.055) ** 2.4;
}

function darkened(color) {
  let shade = color;
  const luminance = ([r, g, b]) => 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
  while (luminance(shade) > MAX_LUMINANCE) shade = shade.map((channel) => channel * 0.94);
  return `rgb(${shade.map(Math.round).join(" ")})`;
}
