/** Pictures and video frames are scaled so their longer side is at most this. */
const MAX_SIDE = 640;

type Size = {width: number; height: number};

/** Draws `source` scaled to fit MAX_SIDE (or to the given size) and returns its pixels. */
export function pixelsOf(source: CanvasImageSource, natural: Size, size?: Size): ImageData {
  const scale = Math.min(1, MAX_SIDE / Math.max(natural.width, natural.height));
  const width = size?.width ?? Math.max(1, Math.round(natural.width * scale));
  const height = size?.height ?? Math.max(1, Math.round(natural.height * scale));
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext('2d')!;
  context.drawImage(source, 0, 0, width, height);
  return context.getImageData(0, 0, width, height);
}

/** The pixels of a loaded picture, scaled like every input (or to the given size). */
export const picture = (image: HTMLImageElement, size?: Size) =>
  pixelsOf(image, {width: image.naturalWidth, height: image.naturalHeight}, size);

/** Loads an image URL as an HTMLImageElement. */
export function loadImage(url: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const image = new Image();
    image.onload = () => resolve(image);
    image.onerror = () => reject(new Error(`cannot load ${url}`));
    image.src = url;
  });
}

/** Draws an ImageData buffer onto a canvas, matching its size. */
export function show(canvas: HTMLCanvasElement | null, data: ImageData) {
  if (!canvas) return;
  canvas.width = data.width;
  canvas.height = data.height;
  canvas.getContext('2d')!.putImageData(data, 0, 0);
}

/** Returns an independent copy of an ImageData buffer. */
export function cloneFrame(frame: ImageData): ImageData {
  return new ImageData(new Uint8ClampedArray(frame.data), frame.width, frame.height);
}
