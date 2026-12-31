export type Wasm = Record<string, (...args: unknown[]) => Uint8Array & string>;

type TemplateTrackResult = {
  overlay(): Uint8Array;
  heatmap(): Uint8Array;
  readout(): string;
  free(): void;
};

export type SlotRequest = {
  fn?: string;
  args: unknown[];
  readoutFn?: string;
  readoutArgs?: unknown[];
};

export type SlotOutcome =
  | {superseded: true}
  | {
      superseded?: false;
      image?: Uint8Array;
      imageMs?: number;
      imageError?: string;
      readoutText?: string;
      readoutMs?: number;
      readoutError?: string;
    };

export type TrackOutcome =
  | {superseded: true}
  | {
      superseded?: false;
      overlay?: Uint8Array;
      heatmap?: Uint8Array;
      readout?: string;
      ms?: number;
      error?: string;
    };

type WorkerJob = {
  id: number;
  base: string;
  version: string;
  kind: 'slot' | 'track';
  body: Record<string, unknown>;
  resolve: (result: SlotOutcome | TrackOutcome) => void;
};

let wasmLoading: Promise<Wasm> | undefined;
let worker: Worker | null | undefined;
let nextId = 1;
let inFlight: WorkerJob | undefined;
const pendingBySlot = new Map<string, WorkerJob>();

const describe = (failure: unknown) => String(failure instanceof Error ? failure.message : failure);

/** `version` changes with every build, so a rebuilt bundle is never served from the browser cache. */
export function loadWasm(base: string, version: string): Promise<Wasm> {
  wasmLoading ??= import(/* webpackIgnore: true */ `${base}wasm/cvg_live.js?v=${version}`).then(async (module) => {
    // The glue resolves the .wasm without our query, so it is given explicitly.
    await module.default({module_or_path: `${base}wasm/cvg_live_bg.wasm?v=${version}`});
    return module as Wasm;
  });
  return wasmLoading;
}

function resolveInFlight(data: Record<string, unknown>) {
  const done = inFlight;
  inFlight = undefined;
  if (done && done.id === data.id) {
    done.resolve(data as SlotOutcome | TrackOutcome);
  }
  pump();
}

function failInFlight(message: string) {
  const done = inFlight;
  inFlight = undefined;
  done?.resolve({error: message, imageError: message});
  pump();
}

function getWorker(base: string, version: string): Worker | null {
  if (worker !== undefined) return worker;
  if (typeof Worker === 'undefined') {
    worker = null;
    return null;
  }
  try {
    const created = new Worker(/* webpackIgnore: true */ `${base}wasm-worker.js?v=${version}`, {type: 'module'});
    created.onmessage = (event) => resolveInFlight(event.data as Record<string, unknown>);
    created.onerror = (event) => failInFlight(`Web Worker error: ${event.message || 'unknown error'}`);
    worker = created;
  } catch {
    worker = null;
  }
  return worker;
}

function pump() {
  if (inFlight || pendingBySlot.size === 0) return;
  const first = pendingBySlot.entries().next();
  if (first.done) return;
  const [slot, job] = first.value;
  pendingBySlot.delete(slot);
  const w = getWorker(job.base, job.version);
  if (!w) {
    inFlight = job;
    void runFallback(job).then((res) => resolveInFlight({id: job.id, ...res}));
    return;
  }
  inFlight = job;
  w.postMessage({id: job.id, base: job.base, version: job.version, kind: job.kind, ...job.body});
}

function enqueue<T extends SlotOutcome | TrackOutcome>(
  slot: string,
  base: string,
  version: string,
  kind: 'slot' | 'track',
  body: Record<string, unknown>,
): Promise<T> {
  const previous = pendingBySlot.get(slot);
  if (previous) {
    previous.resolve({superseded: true});
  }
  return new Promise<T>((resolve) => {
    pendingBySlot.set(slot, {
      id: nextId++,
      base,
      version,
      kind,
      body,
      resolve: resolve as (result: SlotOutcome | TrackOutcome) => void,
    });
    pump();
  });
}

async function runFallback(job: WorkerJob): Promise<Record<string, unknown>> {
  try {
    const wasm = await loadWasm(job.base, job.version);
    if (job.kind === 'track') {
      return fallbackTrack(wasm, job.body.args as unknown[]);
    }
    return fallbackSlot(wasm, job.body as unknown as SlotRequest);
  } catch (failure) {
    const err = `Could not run the example: ${describe(failure)}`;
    return {error: err, imageError: err};
  }
}

function fallbackSlot(wasm: Wasm, req: SlotRequest): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  if (req.fn) {
    try {
      const started = performance.now();
      out.image = new Uint8Array(wasm[req.fn](...req.args));
      out.imageMs = Math.round(performance.now() - started);
    } catch (failure) {
      out.imageError = `"${req.fn}" failed: ${describe(failure)}`;
    }
  }
  if (req.readoutFn) {
    try {
      const started = performance.now();
      out.readoutText = String(wasm[req.readoutFn](...(req.readoutArgs ?? req.args)));
      out.readoutMs = Math.round(performance.now() - started);
    } catch (failure) {
      out.readoutError = `"${req.readoutFn}" failed: ${describe(failure)}`;
    }
  }
  return out;
}

function fallbackTrack(wasm: Wasm, args: unknown[]): Record<string, unknown> {
  if (typeof wasm.track_template_frame !== 'function') {
    return {error: 'cvg-live has no export "track_template_frame": rebuild the wasm (bun run wasm) and hard-reload'};
  }
  const started = performance.now();
  const res = wasm.track_template_frame(...args) as unknown as TemplateTrackResult;
  try {
    return {
      overlay: new Uint8Array(res.overlay()),
      heatmap: new Uint8Array(res.heatmap()),
      readout: String(res.readout()),
      ms: Math.round(performance.now() - started),
    };
  } finally {
    res.free();
  }
}

/** Runs an image export and optional readout export together in the worker, coalescing rapid updates per slot. */
export function runSlotWasm(slot: string, base: string, version: string, req: SlotRequest): Promise<SlotOutcome> {
  return enqueue<SlotOutcome>(slot, base, version, 'slot', {
    fn: req.fn,
    args: req.args,
    readoutFn: req.readoutFn,
    readoutArgs: req.readoutArgs ?? req.args,
  });
}

/** Runs `track_template_frame` in the worker, keeping only the latest queued frame per slot. */
export function runTrackWasm(slot: string, base: string, version: string, args: unknown[]): Promise<TrackOutcome> {
  return enqueue<TrackOutcome>(slot, base, version, 'track', {args});
}
