import type {Region} from './RegionOverlay';
import {drawHeatmapCanvas, drawMatchCanvas, type MatchBox} from './templateCanvas';
import type {Wasm} from './wasm';

export type TemplatePatch = {bytes: Uint8Array; width: number; height: number};
export type BackendRun = {match?: MatchBox; ms?: number; error?: string; skipped?: string; running?: boolean};
export type RunState = {ip: BackendRun; oxi: BackendRun};
export type DrawState = {
  liveFrame?: ImageData;
  frozenFrame?: ImageData;
  region?: Region;
  cut?: Region;
  oxiRun: BackendRun;
  ipRun: BackendRun;
  oxiSearch?: Uint8Array;
  oxiHeatmap?: Uint8Array;
  ipSearch?: Uint8Array;
  ipHeatmap?: Uint8Array;
};

interface WasmMatchResult {
  found_x(): number;
  found_y(): number;
  score(): number;
  template_w(): number;
  template_h(): number;
  score_ox(): number;
  score_oy(): number;
  search_rgba(): Uint8Array;
  heatmap_rgba(): Uint8Array;
  free(): void;
}

export type WorkerMatchJob = {
  generation: number;
  fnName: string;
  frame: Uint8Array;
  fw: number;
  fh: number;
  tmpl: Uint8Array;
  tw: number;
  th: number;
  method: number;
  brighten: number;
  relitBlur: number;
  masked: number;
  withHeatmap: number;
  withPreview: number;
};

export type WorkerMatchReply =
  | {generation: number; ok: true; match: MatchBox; search: Uint8Array; heatmap: Uint8Array; ms: number}
  | {generation: number; ok: false; error: string};

export function cropTemplate(frame?: ImageData, region?: Region): TemplatePatch | undefined {
  if (!frame || !region) return undefined;
  const off = document.createElement('canvas');
  off.width = region.width;
  off.height = region.height;
  off.getContext('2d')!.putImageData(frame, -region.x, -region.y);
  const cropped = off.getContext('2d')!.getImageData(0, 0, region.width, region.height);
  return {bytes: new Uint8Array(cropped.data.buffer), width: cropped.width, height: cropped.height};
}

export function buildWorkerUrl(base: string, path: string, version: string): string {
  const origin = typeof window === 'undefined' ? '' : window.location.origin;
  return `${origin}${base}${path}?v=${version}`;
}

export function runOxipixPass(
  wasm: Wasm,
  oxiFn: string,
  base: (number | Uint8Array)[],
  useOxi: boolean,
  masked: number,
): {run: BackendRun; search?: Uint8Array; heatmap?: Uint8Array} {
  if (!useOxi) return {run: {}};
  if (masked !== 0) {
    return {run: {skipped: 'skipped — circular mask not yet supported by oxipix'}};
  }
  const fn = wasm[oxiFn];
  if (typeof fn !== 'function') {
    return {run: {error: `cvg-live has no export "${oxiFn}": rebuild the wasm (bun run wasm) and hard-reload`}};
  }
  try {
    const t0 = performance.now();
    const res = fn(...base, 1, 1) as unknown as WasmMatchResult;
    try {
      const match: MatchBox = {
        x: res.found_x(), y: res.found_y(), w: res.template_w(), h: res.template_h(),
        score: res.score(), scoreOx: res.score_ox(), scoreOy: res.score_oy(),
      };
      return {
        run: {match, ms: Math.round(performance.now() - t0)},
        search: res.search_rgba(),
        heatmap: res.heatmap_rgba(),
      };
    } finally {
      res.free();
    }
  } catch (e) {
    return {run: {error: e instanceof Error ? e.message : String(e)}};
  }
}

export function redrawCanvases(
  matchCanvas: HTMLCanvasElement | null,
  mapCanvas: HTMLCanvasElement | null,
  s: DrawState,
) {
  if (!s.liveFrame || !s.frozenFrame || !s.region) return;
  drawMatchCanvas(matchCanvas, s.liveFrame, s.oxiSearch ?? s.ipSearch, s.frozenFrame, s.region, s.cut, s.ipRun.match, s.oxiRun.match);
  drawHeatmapCanvas(mapCanvas, s.oxiHeatmap ?? s.ipHeatmap, s.liveFrame.width, s.liveFrame.height, s.ipRun.match, s.oxiRun.match);
}

export function formatRun(run: BackendRun, cut: Region | undefined, isStreaming: boolean): string {
  if (run.error) return run.error;
  if (run.skipped) return run.skipped;
  if (run.running && !run.match) return 'computing…';
  if (!run.match) return 'disabled';
  const {x, y, score} = run.match;
  if (!cut || isStreaming) return `found (${x}, ${y}) · score ${score.toFixed(4)}`;
  return `found (${x}, ${y}) · error ${Math.hypot(x - cut.x, y - cut.y).toFixed(1)} px · score ${score.toFixed(4)}`;
}

export function formatTiming(run: BackendRun): string | undefined {
  if (run.ms !== undefined && run.running) return `· ${run.ms} ms (updating…)`;
  if (run.ms !== undefined) return `· ${run.ms} ms`;
  if (run.running) return '· async worker';
  return undefined;
}

export function applyWorkerReplyToState(reply: WorkerMatchReply, s: DrawState): void {
  if (reply.ok) {
    s.ipRun = {match: reply.match, ms: reply.ms, running: false};
    if (reply.search.byteLength > 0) s.ipSearch = reply.search;
    if (reply.heatmap.byteLength > 0) s.ipHeatmap = reply.heatmap;
  } else {
    s.ipRun = {error: reply.error, running: false};
  }
}

export function nextIpState(prev: DrawState, useIp: boolean, keepOld: boolean): void {
  if (!useIp) {
    prev.ipRun = {};
    prev.ipSearch = undefined;
    prev.ipHeatmap = undefined;
    return;
  }
  prev.ipRun = keepOld ? {...prev.ipRun, running: true} : {running: true};
  if (!keepOld) {
    prev.ipSearch = undefined;
    prev.ipHeatmap = undefined;
  }
}

/** Runs slow template-matching WASM calls off the main thread with latest-wins coalescing (queue depth 1). */
export class TemplateWorkerClient {
  private worker: Worker | null = null;
  private busy = false;
  private pending: WorkerMatchJob | null = null;
  private nextId = 1;

  constructor(
    workerUrl: string,
    private readonly jsUrl: string,
    private readonly wasmUrl: string,
    private readonly onReply: (reply: WorkerMatchReply) => void,
  ) {
    if (typeof Worker === 'undefined') return;
    const worker = new Worker(workerUrl, {type: 'module'});
    worker.onmessage = (event: MessageEvent<WorkerMatchReply>) => this.handleMessage(event.data);
    worker.onerror = (event) => this.handleError(event.message || 'template-match worker failed');
    this.worker = worker;
  }

  isAvailable(): boolean {
    return this.worker !== null;
  }

  submit(job: WorkerMatchJob): void {
    if (!this.worker) return;
    if (this.busy) {
      this.pending = job;
      return;
    }
    this.dispatch(job);
  }

  cancelPending(): void {
    this.pending = null;
  }

  dispose(): void {
    this.pending = null;
    this.busy = false;
    this.worker?.terminate();
    this.worker = null;
  }

  private dispatch(job: WorkerMatchJob): void {
    if (!this.worker) return;
    this.busy = true;
    // Copy buffers so the main thread's ImageData and template crop are never detached.
    const frame = new Uint8Array(job.frame);
    const tmpl = new Uint8Array(job.tmpl);
    this.worker.postMessage(
      {
        id: this.nextId++,
        jsUrl: this.jsUrl,
        wasmUrl: this.wasmUrl,
        ...job,
        frame,
        tmpl,
      },
      [frame.buffer, tmpl.buffer],
    );
  }

  private finishTurn(reply: WorkerMatchReply): void {
    this.busy = false;
    this.onReply(reply);
    if (this.pending) {
      const next = this.pending;
      this.pending = null;
      this.dispatch(next);
    }
  }

  private handleMessage(reply: WorkerMatchReply): void {
    this.finishTurn(reply);
  }

  private handleError(error: string): void {
    this.finishTurn({generation: -1, ok: false, error});
  }
}
