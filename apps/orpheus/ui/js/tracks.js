/** A track as a row of a list. */
import { iconButton } from "./buttons.js";
import { coverImage } from "./cover.js";
import { isKept, markKept } from "./downloads.js";
import { duration } from "./dom.js";
import { icon } from "./icons.js";
import { addToQueue, openMenu } from "./menu.js";
import { saveButton } from "./save.js";
import { start } from "./session.js";
import { onSwipeRight } from "./swipe.js";
import { text } from "./texts.js";

function description(track, tag, detail = track.artist, lead = coverImage(track.cover)) {
  const created = document.createElement(tag);
  const names = document.createElement("span");
  const title = document.createElement("span");
  const artist = document.createElement("small");
  const length = document.createElement("small");
  created.className = "track";
  names.className = "track-names";
  title.textContent = track.title;
  artist.textContent = detail;
  artist.dataset.kept = track.id;
  markKept(artist, isKept(track.id));
  length.textContent = duration(track.seconds);
  names.append(title, artist);
  created.append(lead, names, length);
  return created;
}

function moreButton(track) {
  const more = iconButton("more", text("track.menu", { title: track.title }), () =>
    openMenu(track, more),
  );
  return more;
}

/** A row that swipes to the queue, with its buttons after the track. */
function trackRow(track, play, buttons) {
  const row = document.createElement("li");
  // Stands for the swipe where there is a mouse.
  const queue = iconButton("list-plus", text("queue.add"), () => addToQueue(track));
  queue.classList.add("row-add", "desktop-only");
  // Uncovered as the row slides away, to say what releasing does.
  const reveal = document.createElement("span");
  const body = document.createElement("div");
  reveal.className = "swipe-reveal";
  reveal.append(icon("list-plus"));
  body.className = "row-body";
  body.append(play, queue, ...buttons);
  row.className = "swipeable";
  row.append(reveal, body);
  onSwipeRight(body, () => addToQueue(track));
  return row;
}

export function resultRow(track, index) {
  const play = description(track, "button");
  play.type = "button";
  play.addEventListener("click", () => start("play", { index }, track));
  // After the button shown on hover, so that no hole is left between it and the others.
  const length = play.lastElementChild;
  length.className = "length";
  return trackRow(track, play, [length, saveButton(track), moreButton(track)]);
}

/** A row whose detail already says all there is, the length not repeated after it. */
function detailedRow(track, action, detail, lead) {
  const play = description(track, "button", detail, lead);
  play.type = "button";
  play.classList.add("detailed");
  play.addEventListener("click", action);
  return trackRow(track, play, [saveButton(track), moreButton(track)]);
}

/** In a playlist the length goes with the artist, which leaves room for the title. */
export function playlistRow(track, action) {
  const length = duration(track.seconds);
  return detailedRow(track, action, length ? `${track.artist} · ${length}` : track.artist);
}

/** On the artist's page, their name would only repeat itself. */
export function popularRow(track, action) {
  return detailedRow(track, action, duration(track.seconds));
}

/** On the album's page, the place in the album stands for the cover all share. */
export function numberedRow(track, number, action) {
  const place = document.createElement("span");
  place.className = "place";
  place.textContent = number;
  return detailedRow(track, action, duration(track.seconds), place);
}

/** A track of the history, which tapping plays again. */
export function recentCard(track) {
  const row = document.createElement("li");
  const play = document.createElement("button");
  const names = document.createElement("span");
  const title = document.createElement("span");
  const artist = document.createElement("small");
  play.type = "button";
  play.className = "card";
  names.className = "track-names";
  title.textContent = track.title;
  artist.textContent = track.artist;
  names.append(title, artist);
  play.append(coverImage(track.cover), names);
  play.addEventListener("click", () => start("play_recent", { track: track.id }, track));
  row.append(play);
  return row;
}

export function queueRow(track, isCurrent = false) {
  const row = document.createElement("li");
  if (isCurrent) row.className = "current";
  row.append(description(track, "div"));
  return row;
}
