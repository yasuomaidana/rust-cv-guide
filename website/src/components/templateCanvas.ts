import type {Region} from './RegionOverlay';

export type MatchBox = {
  x: number;
  y: number;
  w: number;
  h: number;
  score: number;
  scoreOx: number;
  scoreOy: number;
};

export const CUT_COLOR = '#22c55e';
export const IMAGEPROC_COLOR = '#00d4ff';
export const OXIPIX_COLOR = '#ff2828';

function drawCornerBrackets(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number) {
  const len = Math.max(6, Math.min(12, Math.floor(Math.min(w, h) / 3)));
  ctx.save();
  ctx.strokeStyle = CUT_COLOR;
  ctx.lineWidth = 2;
  ctx.setLineDash([]);
  ctx.beginPath();
  // Top-left
  ctx.moveTo(x, y + len);
  ctx.lineTo(x, y);
  ctx.lineTo(x + len, y);
  // Top-right
  ctx.moveTo(x + w - len, y);
  ctx.lineTo(x + w, y);
  ctx.lineTo(x + w, y + len);
  // Bottom-right
  ctx.moveTo(x + w, y + h - len);
  ctx.lineTo(x + w, y + h);
  ctx.lineTo(x + w - len, y + h);
  // Bottom-left
  ctx.moveTo(x + len, y + h);
  ctx.lineTo(x, y + h);
  ctx.lineTo(x, y + h - len);
  ctx.stroke();
  ctx.restore();
}

function drawTemplateInset(ctx: CanvasRenderingContext2D, templateFrame: ImageData, region: Region) {
  const margin = 4;
  if (region.width + margin * 2 + 4 > ctx.canvas.width || region.height + margin * 2 + 4 > ctx.canvas.height) {
    return;
  }
  const off = document.createElement('canvas');
  off.width = region.width;
  off.height = region.height;
  off.getContext('2d')!.putImageData(templateFrame, -region.x, -region.y);
  ctx.save();
  ctx.fillStyle = '#ffffff';
  ctx.fillRect(margin, margin, region.width + 4, region.height + 4);
  ctx.drawImage(off, margin + 2, margin + 2);
  ctx.restore();
}

function drawStyledRect(
  ctx: CanvasRenderingContext2D,
  box: MatchBox,
  color: string,
  dash: number[],
) {
  ctx.save();
  ctx.strokeStyle = color;
  ctx.lineWidth = 2;
  ctx.setLineDash(dash);
  ctx.strokeRect(box.x + 0.5, box.y + 0.5, box.w, box.h);
  ctx.restore();
}

/** Draws the match canvas with ground-truth cut brackets (still mode), solid cyan imageproc box, and dashed red oxipix box. */
export function drawMatchCanvas(
  canvas: HTMLCanvasElement | null,
  baseFrame: ImageData,
  searchRgba: Uint8Array | undefined,
  templateFrame: ImageData,
  templateRegion: Region,
  cutRegion: Region | undefined,
  ipMatch: MatchBox | undefined,
  oxiMatch: MatchBox | undefined,
) {
  if (!canvas) return;
  canvas.width = baseFrame.width;
  canvas.height = baseFrame.height;
  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  const bg =
    searchRgba && searchRgba.length === baseFrame.width * baseFrame.height * 4
      ? new ImageData(new Uint8ClampedArray(searchRgba), baseFrame.width, baseFrame.height)
      : baseFrame;
  ctx.putImageData(bg, 0, 0);

  if (cutRegion) {
    drawCornerBrackets(ctx, cutRegion.x - 2, cutRegion.y - 2, cutRegion.width + 4, cutRegion.height + 4);
  }
  if (ipMatch) {
    drawStyledRect(ctx, ipMatch, IMAGEPROC_COLOR, []);
  }
  if (oxiMatch) {
    drawStyledRect(ctx, oxiMatch, OXIPIX_COLOR, [6, 6]);
  }
  drawTemplateInset(ctx, templateFrame, templateRegion);
}

function drawPeakCross(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  color: string,
  diagonal: boolean,
) {
  const r = 6;
  ctx.save();
  ctx.strokeStyle = color;
  ctx.lineWidth = 2;
  ctx.beginPath();
  if (diagonal) {
    ctx.moveTo(x - r, y - r);
    ctx.lineTo(x + r, y + r);
    ctx.moveTo(x + r, y - r);
    ctx.lineTo(x - r, y + r);
  } else {
    ctx.moveTo(x - r, y);
    ctx.lineTo(x + r, y);
    ctx.moveTo(x, y - r);
    ctx.lineTo(x, y + r);
  }
  ctx.stroke();
  ctx.restore();
}

/** Draws the score heatmap with distinct peak markers: cyan `+` for imageproc and red `×` for oxipix. */
export function drawHeatmapCanvas(
  canvas: HTMLCanvasElement | null,
  heatmapRgba: Uint8Array | undefined,
  width: number,
  height: number,
  ipMatch: MatchBox | undefined,
  oxiMatch: MatchBox | undefined,
) {
  if (!canvas || !heatmapRgba || heatmapRgba.length !== width * height * 4) return;
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  ctx.putImageData(new ImageData(new Uint8ClampedArray(heatmapRgba), width, height), 0, 0);
  if (ipMatch) {
    drawPeakCross(ctx, ipMatch.scoreOx + ipMatch.x, ipMatch.scoreOy + ipMatch.y, IMAGEPROC_COLOR, false);
  }
  if (oxiMatch) {
    drawPeakCross(ctx, oxiMatch.scoreOx + oxiMatch.x, oxiMatch.scoreOy + oxiMatch.y, OXIPIX_COLOR, true);
  }
}
