/**
 * Text too long for its line goes round, as on the display of an old radio. Only for
 * what is in use: the current track, and what is pointed at or focused.
 */

const LINES = [
  ".track-names > span",
  ".track-names small",
  "#now-title",
  "#now-artist",
  "#source-name",
  "#menu-title",
  "#menu-artist",
].join();

/** The lines about the current or chosen track, always in use. */
const ALWAYS = "#now-title, #now-artist, #source-name, #menu-title, #menu-artist";
/** What puts the lines inside it in use. */
const IN_USE = ".current, .playing, li:hover, li:focus-within";

/** Pixels per second, slow enough to be read. */
const SPEED = 30;
/** The time the start of a line stays in place before each turn. */
const PAUSE = 2000;
/** Shorter before the first turn, so that pointing at a line shows it moves. */
const LEAD = 500;

const still = matchMedia("(prefers-reduced-motion: reduce)");
/** The lines that overflow, with what their turn takes. */
const turning = new WeakMap();
/** Those of them in sight, the only ones to move. */
const moving = new Set();
/** Since when each text in use turns, so that a list drawn again does not start it over. */
const starts = new Map();
const watched = new WeakSet();
let frame = null;

// Scrolled by hand: a text indent that is animated does not repaint the window.
function step(now) {
  frame = null;
  for (const line of moving) {
    if (!line.isConnected) {
      moving.delete(line);
      continue;
    }
    const state = turning.get(line);
    if (!line.matches(ALWAYS) && !line.closest(IN_USE)) {
      rest(line, state);
      continue;
    }
    if (!starts.has(state.key)) starts.set(state.key, now - PAUSE + LEAD);
    state.used = true;
    const time = (1000 * state.turn) / SPEED;
    const elapsed = Math.max(now - starts.get(state.key), 0) % (PAUSE + time);
    line.scrollLeft = Math.max(elapsed - PAUSE, 0) * (SPEED / 1000);
  }
  run();
}

/** Back to the start of the text, to turn from there the next time. */
function rest(line, state) {
  if (!state.used) return;
  state.used = false;
  starts.delete(state.key);
  line.scrollLeft = 0;
}

function run() {
  if (moving.size && frame === null) frame = requestAnimationFrame(step);
}

const resized = new ResizeObserver((entries) => {
  for (const { target } of entries) fit(target);
});
const seen = new IntersectionObserver((entries) => {
  for (const { target, isIntersecting } of entries) {
    const line = turning.get(target);
    if (!line) continue;
    if (isIntersecting) moving.add(target);
    else moving.delete(target);
  }
  run();
});

function stop(line) {
  turning.delete(line);
  moving.delete(line);
  delete line.dataset.marquee;
  line.scrollLeft = 0;
}

/** Turns a line that overflows, leaving one that already turns as it should. */
function fit(line) {
  const key = () => `${line.textContent}|${line.clientWidth}`;
  if (turning.get(line)?.key === key()) return;
  stop(line);
  const width = line.scrollWidth;
  if (still.matches || !line.clientWidth || width <= line.clientWidth) return;
  // The style sheet writes the text a second time after the first, which closes the loop.
  line.dataset.marquee = line.textContent;
  const turn = line.scrollWidth - width;
  // Read again: the second copy can widen a line that takes the width of its text.
  turning.set(line, { key: key(), turn, used: false });
  // Asks again whether it is in sight, now that it has something to move.
  seen.unobserve(line);
  seen.observe(line);
}

function watch(line) {
  if (!watched.has(line)) {
    watched.add(line);
    resized.observe(line);
    seen.observe(line);
  }
  fit(line);
}

function changed(node) {
  const element = node instanceof Element ? node : node.parentElement;
  if (!element) return;
  const line = element.closest(LINES);
  if (line) return watch(line);
  element.querySelectorAll(LINES).forEach(watch);
}

export function turnLongLines() {
  new MutationObserver((mutations) => {
    for (const { target } of mutations) changed(target);
  }).observe(document.body, { childList: true, characterData: true, subtree: true });
  still.addEventListener("change", () => document.querySelectorAll(LINES).forEach(fit));
  document.querySelectorAll(LINES).forEach(watch);
}
