/** Every text of the interface, so that another language only has to replace this file. */
const texts = {
  "nav.label": "Main",
  "nav.home": "Home",
  "nav.search": "Search",
  "nav.collapse": "Collapse the sidebar",
  "nav.expand": "Expand the sidebar",
  "home.recent": "Recently played",
  "home.empty": "The tracks you listen to will show up here.",
  "search.songs": "Songs",
  "search.placeholder": "Title, artist…",
  "search.label": "Search",
  "search.submit": "Search",
  "search.empty": "Search for a track to start.",
  "track.menu": "More actions for {title}",
  "queue.title": "Queue",
  "queue.open": "Open the queue",
  "queue.back": "Back to the player",
  "queue.close": "Close the queue",
  "queue.nowPlaying": "Now playing",
  "queue.byHand": "Added to queue",
  "queue.coming": "Next",
  "queue.nextUp": "Next up",
  "queue.empty": "The queue is empty.",
  "queue.add": "Add to queue",
  "queue.added": "Added to queue",
  "queue.over": "End of the queue",
  "player.close": "Close the player",
  "player.fromSearch": "Playing from search",
  "player.nothing": "Nothing playing",
  "player.position": "Position in the track",
  "player.previous": "Previous track",
  "player.play": "Play",
  "player.pause": "Pause",
  "player.next": "Next track",
  "player.shuffle": "Shuffle",
  "player.repeat.off": "Repeat: off",
  "player.repeat.all": "Repeat: all",
  "player.repeat.one": "Repeat: one",
  "player.volume": "Volume",
};

export function text(key, values = {}) {
  return texts[key].replace(/\{(\w+)\}/g, (_, name) => values[name]);
}

/** Fills the texts the page asks for in its `data-` attributes. */
export function translate(root) {
  for (const node of root.querySelectorAll("[data-text]")) {
    node.textContent = text(node.dataset.text);
  }
  for (const node of root.querySelectorAll("[data-label]")) {
    node.setAttribute("aria-label", text(node.dataset.label));
  }
  for (const node of root.querySelectorAll("[data-placeholder]")) {
    node.placeholder = text(node.dataset.placeholder);
  }
}
