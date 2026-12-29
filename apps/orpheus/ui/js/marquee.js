/** Text too long for its line goes round, as on the display of an old radio. */

const LINES = [
  ".track-names span",
  ".track-names small",
  "#now-title",
  "#now-artist",
  "#source-name",
  "#menu-title",
  "#menu-artist",
].join();

/** Pixels per second, slow enough to be read. */
const SPEED = 30;
/** The time the start of a line stays in place before each turn. */
const PAUSE = 2000;

const still = matchMedia("(prefers-reduced-motion: reduce)");
const turning = new WeakMap();
const watched = new WeakSet();

const resized = new ResizeObserver((entries) => entries.forEach(({ target }) => fit(target)));
// Only the lines in sight move.
const seen = new IntersectionObserver((entries) =>
  entries.forEach(({ target, isIntersecting }) =>
    turning.get(target)?.animation[isIntersecting ? "play" : "pause"](),
  ),
);

function stop(line) {
  turning.get(line)?.animation.cancel();
  turning.delete(line);
  delete line.dataset.marquee;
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
  const time = (1000 * turn) / SPEED;
  const animation = line.animate(
    [
      { textIndent: "0px", offset: 0 },
      { textIndent: "0px", offset: PAUSE / (PAUSE + time) },
      { textIndent: `-${turn}px`, offset: 1 },
    ],
    { duration: PAUSE + time, iterations: Infinity },
  );
  // Read again: the second copy can widen a line that takes the width of its text.
  turning.set(line, { key: key(), animation });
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
  new MutationObserver((mutations) => mutations.forEach(({ target }) => changed(target))).observe(
    document.body,
    { childList: true, characterData: true, subtree: true },
  );
  still.addEventListener("change", () => document.querySelectorAll(LINES).forEach(fit));
  document.querySelectorAll(LINES).forEach(watch);
}
