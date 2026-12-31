/** Pictures and video frames are scaled so their longer side is at most this. */
const MAX_SIDE = 640;

type Size = {width: number; height: number};

let scratchCanvas: HTMLCanvasElement | undefined;
let scratchContext: CanvasRenderingContext2D | null | undefined;

function getScratch(width: number, height: number): CanvasRenderingContext2D {
  if (!scratchCanvas) {
    scratchCanvas = document.createElement('canvas');
    scratchContext = scratchCanvas.getContext('2d', {willReadFrequently: true});
  }
  if (scratchCanvas.width !== width) scratchCanvas.width = width;
  if (scratchCanvas.height !== height) scratchCanvas.height = height;
  return scratchContext!;
}

/** Draws `source` scaled to fit MAX_SIDE (or to the given size) and returns its pixels. */
export function pixelsOf(source: CanvasImageSource, natural: Size, size?: Size): ImageData {
  const scale = Math.min(1, MAX_SIDE / Math.max(natural.width, natural.height));
  const width = size?.width ?? Math.max(1, Math.round(natural.width * scale));
  const height = size?.height ?? Math.max(1, Math.round(natural.height * scale));
  const context = getScratch(width, height);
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

/** Wraps transferred RGBA bytes in an ImageData without copying the backing buffer. */
export function imageDataFromBytes(bytes: Uint8Array, width: number, height: number): ImageData {
  return new ImageData(new Uint8ClampedArray(bytes.buffer as ArrayBuffer, bytes.byteOffset, bytes.byteLength), width, height);
}

/** Draws an ImageData buffer onto a canvas, resizing the backing store only when dimensions change. */
export function show(canvas: HTMLCanvasElement | null, data: ImageData) {
  if (!canvas) return;
  if (canvas.width !== data.width) canvas.width = data.width;
  if (canvas.height !== data.height) canvas.height = data.height;
  canvas.getContext('2d')!.putImageData(data, 0, 0);
}

/** Returns an independent copy of an ImageData buffer. */
export function cloneFrame(frame: ImageData): ImageData {
  return new ImageData(new Uint8ClampedArray(frame.data), frame.width, frame.height);
}
