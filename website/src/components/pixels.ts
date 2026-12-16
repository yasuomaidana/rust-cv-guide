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
