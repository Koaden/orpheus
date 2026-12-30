/** The lists of tracks: the results of the search and the queue. */
import { duration } from "./dom.js";
import { run, start, say } from "./session.js";
import { text } from "./texts.js";

function button(label, description, action) {
  const created = document.createElement("button");
  created.type = "button";
  created.textContent = label;
  created.setAttribute("aria-label", description);
  created.addEventListener("click", action);
  return created;
}

function description(track, tag) {
  const created = document.createElement(tag);
  const title = document.createElement("span");
  const details = document.createElement("small");
  created.className = "track";
  title.textContent = track.title;
  details.textContent = [track.artist, duration(track.seconds)].filter(Boolean).join(" · ");
  created.append(title, details);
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
  play.addEventListener("click", () => start("play", { index }));
  row.append(
    play,
    button("▶≡", text("results.playFrom"), () => start("play_from", { index })),
    button("+", text("queue.add"), () => add(index)),
  );
  return row;
}

export function queueRow(track, isCurrent) {
  const row = document.createElement("li");
  if (isCurrent) row.className = "current";
  row.append(description(track, "div"));
  return row;
}
