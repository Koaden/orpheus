/** A track as a row of a list. */
import { iconButton } from "./buttons.js";
import { duration } from "./dom.js";
import { icon } from "./icons.js";
import { openMenu } from "./menu.js";
import { run, start, say } from "./session.js";
import { onSwipeRight } from "./swipe.js";
import { text } from "./texts.js";

function description(track, tag) {
  const created = document.createElement(tag);
  const names = document.createElement("span");
  const title = document.createElement("span");
  const artist = document.createElement("small");
  const length = document.createElement("small");
  created.className = "track";
  names.className = "track-names";
  title.textContent = track.title;
  artist.textContent = track.artist;
  length.textContent = duration(track.seconds);
  names.append(title, artist);
  created.append(names, length);
  return created;
}

async function add(index) {
  const { failed } = await run("add", { index });
  if (!failed) say(text("queue.added"));
}

export function resultRow(track, index) {
  const row = document.createElement("li");
  const play = description(track, "button");
  play.type = "button";
  play.addEventListener("click", () => start("play", { index }, track));
  const more = iconButton("more", text("track.menu", { title: track.title }), () =>
    openMenu(track, () => add(index), more),
  );
  // Stands for the swipe where there is a mouse.
  const queue = iconButton("list-plus", text("queue.add"), () => add(index));
  queue.classList.add("row-add", "desktop-only");
  // Uncovered as the row slides away, to say what releasing does.
  const reveal = document.createElement("span");
  const body = document.createElement("div");
  reveal.className = "swipe-reveal";
  reveal.append(icon("list-plus"));
  body.className = "row-body";
  body.append(play, queue, more);
  row.className = "swipeable";
  row.append(reveal, body);
  onSwipeRight(body, () => add(index));
  return row;
}

/** A track of the history, which tapping plays again. */
export function recentRow(track) {
  const row = document.createElement("li");
  const play = description(track, "button");
  const body = document.createElement("div");
  play.type = "button";
  play.addEventListener("click", () => start("play_recent", { track: track.id }, track));
  body.className = "row-body";
  body.append(play);
  row.append(body);
  return row;
}

export function queueRow(track, isCurrent = false) {
  const row = document.createElement("li");
  if (isCurrent) row.className = "current";
  row.append(description(track, "div"));
  return row;
}
