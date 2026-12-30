/** A track as a row of a list. */
import { iconButton } from "./buttons.js";
import { coverImage } from "./cover.js";
import { creditNames } from "./credits.js";
import { desktop, duration } from "./dom.js";
import { isKept, markKept } from "./downloads.js";
import { icon } from "./icons.js";
import { goToArtist } from "./links.js";
import { addToQueue, openMenu } from "./menu.js";
import { saveButton } from "./save.js";
import { start } from "./session.js";
import { onSwipeRight } from "./swipe.js";
import { text } from "./texts.js";

/**
 * The artist's name, which leads to their page where there is a mouse. A finger aims
 * too roughly: the whole row plays, and the menu of the track leads there.
 */
function artistNames(track) {
  const name = () => document.createElement("span");
  return creditNames(track, name, goToArtist, () => desktop.matches);
}

function description(track, tag, detail = artistNames(track), lead = coverImage(track.cover)) {
  const created = document.createElement(tag);
  const names = document.createElement("span");
  const title = document.createElement("span");
  const artist = document.createElement("small");
  const length = document.createElement("small");
  created.className = "track";
  names.className = "track-names";
  title.textContent = track.title;
  artist.append(...detail);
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
  length.className = "length desktop-only";
  // Under a finger there is no column for it: it follows the artist.
  if (length.textContent) {
    const after = document.createElement("span");
    after.className = "mobile-only";
    after.textContent = ` · ${length.textContent}`;
    play.querySelector("small").append(after);
  }
  const buttons = [length, saveButton(track), moreButton(track)];
  return trackRow(track, play, buttons);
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
  const detail = [...artistNames(track), ...(length ? [` · ${length}`] : [])];
  return detailedRow(track, action, detail);
}

/** On the artist's page, their name would only repeat itself. */
export function popularRow(track, action) {
  return detailedRow(track, action, [duration(track.seconds)]);
}

/** On the album's page, the place in the album stands for the cover all share. */
export function numberedRow(track, number, action) {
  const place = document.createElement("span");
  place.className = "place";
  place.textContent = number;
  return detailedRow(track, action, [duration(track.seconds)], place);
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
  artist.append(...artistNames(track));
  names.append(title, artist);
  play.dataset.kept = track.id;
  play.classList.toggle("kept", isKept(track.id));
  play.append(coverImage(track.cover), names);
  play.addEventListener("click", () => start("play_recent", { track: track.id }, track));
  row.append(play);
  return row;
}

export function queueRow(track, play) {
  const row = document.createElement("li");
  const described = description(track, play ? "button" : "div");
  row.append(described);
  if (play) {
    described.type = "button";
    described.addEventListener("click", play);
  } else {
    row.className = "current";
    row.append(saveButton(track), moreButton(track));
  }
  return row;
}
