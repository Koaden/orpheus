/** An image of the device, made small enough to be kept with a playlist. */

const SIDE = 512;

/** The middle square of the file, as a data URL. Fails for what is not an image. */
export async function shrink(file) {
  const image = await createImageBitmap(file);
  const side = Math.min(image.width, image.height);
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = Math.min(side, SIDE);
  const left = (image.width - side) / 2;
  const top = (image.height - side) / 2;
  canvas
    .getContext("2d")
    .drawImage(image, left, top, side, side, 0, 0, canvas.width, canvas.height);
  image.close();
  return canvas.toDataURL("image/jpeg", 0.85);
}
