/** From a track to the page of its artist or of its album, wherever it is shown. */
import { openAlbum } from "./album.js";
import { openArtist } from "./artist.js";

/** The screen or the sheet the track is shown on would cover the page. */
function uncover() {
  for (const dialog of document.querySelectorAll("dialog:modal")) dialog.close();
}

export function goToArtist({ artist_id }) {
  uncover();
  openArtist(artist_id);
}

export function goToAlbum({ album }) {
  uncover();
  openAlbum(album);
}
