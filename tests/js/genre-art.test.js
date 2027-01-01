import assert from "node:assert/strict";
import { test } from "node:test";
import "./browser.js";

globalThis.document.createElement = (tag) => ({
  tag,
  children: [],
  dataset: {},
  style: { setProperty() {} },
  append(...children) {
    this.children.push(...children);
  },
  getAttribute: () => null,
  removeAttribute() {},
});

const { mixArt } = await import("../../apps/orpheus/ui/js/genre-art.js");

test("the mix of a genre is covered with its name", () => {
  const art = mixArt("genre:Rock & Run!", null);

  assert.equal(art.children.at(-1).textContent, "Rock & Run!");
});

test("the mix of an artist keeps the cover of their track", () => {
  const art = mixArt("Queen", "queen.jpg");

  assert.equal(art.tag, "img");
  assert.equal(art.src, "queen.jpg");
});
