/** The quick add button: likes a track, or once liked, says where it is kept. */
import { iconButton } from "./buttons.js";
import { icon } from "./icons.js";
import { openPicker } from "./picker.js";
import { change } from "./playlists.js";
import { onRender, say, view } from "./session.js";
import { text } from "./texts.js";

const isLiked = (track) => view.liked?.includes(track.id) ?? false;

async function press(track) {
  if (isLiked(track)) return openPicker(track);
  const { failed } = await change("like", { track: track.id });
  if (!failed) say(text("playlist.likedAdded"));
}

/** The mark of what is kept in the library, on the button that keeps it. */
export function paintMark(button, marked, label) {
  button.classList.toggle("saved", marked);
  button.replaceChildren(icon(marked ? "circle-check" : "circle-plus"));
  button.setAttribute("aria-label", label);
}

export function paintSave(button, track) {
  const liked = Boolean(track) && isLiked(track);
  paintMark(button, liked, text(liked ? "playlist.edit" : "playlist.like"));
}

export function saveButton(track) {
  const button = iconButton("circle-plus", "", () => press(track));
  button.classList.add("save");
  button.dataset.track = track.id;
  paintSave(button, track);
  return button;
}

/** The buttons that stay on screen, for whatever is playing. */
export function listenToSaveButtons() {
  // Rows are drawn once: their mark follows the playlists from here.
  onRender(() => {
    for (const button of document.querySelectorAll("[data-track]")) {
      paintSave(button, { id: button.dataset.track });
    }
  });
  for (const button of document.querySelectorAll("[data-save]")) {
    button.addEventListener("click", () => view.now && press(view.now));
  }
}
