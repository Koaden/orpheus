/** Where the listening is among the paired devices, and how to move it. */

/** The id of the device listened to, null for this one. */
export function listenedOn(playingHere, around) {
  if (playingHere) return null;
  return around.find(({ reached, playing }) => reached && playing)?.id ?? null;
}

/**
 * The commands which bring the listening to `target`, in order. It is first taken from
 * the device that has it, then given to another.
 */
export function movesTo(target, { current, somethingHere }) {
  if (target === current) return [];
  const moves = current === null ? [] : [["listen_here", { id: current }]];
  if (target === null) return moves;
  if (current === null && !somethingHere) return [];
  return [...moves, ["send_to", { id: target }]];
}
