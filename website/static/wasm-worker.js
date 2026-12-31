let wasmPromise;

function describe(failure) {
  return String(failure instanceof Error ? failure.message : failure);
}

function ownedBytes(raw) {
  const bytes = raw instanceof Uint8Array ? raw : new Uint8Array(raw);
  return bytes.byteOffset === 0 && bytes.byteLength === bytes.buffer.byteLength ? bytes : bytes.slice();
}

function ensureWasm(base, version) {
  if (!wasmPromise) {
    const jsUrl = new URL(`${base}wasm/cvg_live.js?v=${version}`, self.location.origin).href;
    const wasmUrl = new URL(`${base}wasm/cvg_live_bg.wasm?v=${version}`, self.location.origin).href;
    wasmPromise = import(/* @vite-ignore */ jsUrl).then(async (mod) => {
      await mod.default({module_or_path: wasmUrl});
      return mod;
    });
  }
  return wasmPromise;
}

function missingExport(name) {
  return `cvg-live has no export "${name}": rebuild the wasm (bun run wasm) and hard-reload`;
}

function runTimed(wasm, fn, args, onMissing, onResult) {
  if (!fn) return null;
  if (typeof wasm[fn] !== 'function') return {error: onMissing(fn)};
  try {
    const started = performance.now();
    const value = onResult(wasm[fn](...args));
    return {value, ms: Math.round(performance.now() - started)};
  } catch (failure) {
    return {error: `"${fn}" failed: ${describe(failure)}`};
  }
}

function runImage(wasm, fn, args) {
  const res = runTimed(wasm, fn, args, missingExport, ownedBytes);
  if (!res) return {};
  return res.error ? {imageError: res.error} : {image: res.value, imageMs: res.ms};
}

function runText(wasm, fn, args) {
  const res = runTimed(wasm, fn, args, (name) => `no export "${name}"`, String);
  if (!res) return {};
  return res.error ? {readoutError: res.error} : {readoutText: res.value, readoutMs: res.ms};
}

function handleSlot(wasm, msg) {
  const img = runImage(wasm, msg.fn, msg.args);
  const txt = runText(wasm, msg.readoutFn, msg.readoutArgs);
  const transfer = img.image ? [img.image.buffer] : [];
  return {payload: {id: msg.id, ...img, ...txt}, transfer};
}

function handleImage(wasm, msg) {
  const img = runImage(wasm, msg.fn, msg.args);
  const transfer = img.image ? [img.image.buffer] : [];
  return {payload: {id: msg.id, bytes: img.image, ms: img.imageMs, error: img.imageError}, transfer};
}

function handleText(wasm, msg) {
  const txt = runText(wasm, msg.fn, msg.args);
  return {payload: {id: msg.id, text: txt.readoutText, ms: txt.readoutMs, error: txt.readoutError}, transfer: []};
}

function handleTrack(wasm, msg) {
  if (typeof wasm.track_template_frame !== 'function') {
    return {payload: {id: msg.id, error: missingExport('track_template_frame')}, transfer: []};
  }
  const started = performance.now();
  let res;
  try {
    res = wasm.track_template_frame(...msg.args);
    const overlay = ownedBytes(res.overlay());
    const heatmap = ownedBytes(res.heatmap());
    const readout = String(res.readout());
    const ms = Math.round(performance.now() - started);
    return {payload: {id: msg.id, overlay, heatmap, readout, ms}, transfer: [overlay.buffer, heatmap.buffer]};
  } catch (failure) {
    return {payload: {id: msg.id, error: `"track_template_frame" failed: ${describe(failure)}`}, transfer: []};
  } finally {
    res?.free?.();
  }
}

function dispatch(wasm, msg) {
  if (msg.kind === 'slot') return handleSlot(wasm, msg);
  if (msg.kind === 'image') return handleImage(wasm, msg);
  if (msg.kind === 'text') return handleText(wasm, msg);
  if (msg.kind === 'track') return handleTrack(wasm, msg);
  return {payload: {id: msg.id, error: `unknown worker request kind "${msg.kind}"`}, transfer: []};
}

self.onmessage = async (event) => {
  const msg = event.data;
  try {
    const wasm = await ensureWasm(msg.base, msg.version);
    const {payload, transfer} = dispatch(wasm, msg);
    self.postMessage(payload, transfer);
  } catch (failure) {
    const err = `Could not run the example: ${describe(failure)}`;
    self.postMessage({id: msg.id, error: err, imageError: msg.fn ? err : undefined, readoutError: msg.readoutFn ? err : undefined});
  }
};
