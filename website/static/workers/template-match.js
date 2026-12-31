let wasmPromise = null;

async function getWasm(jsUrl, wasmUrl) {
  if (!wasmPromise) {
    wasmPromise = import(jsUrl).then(async (mod) => {
      await mod.default({module_or_path: wasmUrl});
      return mod;
    });
  }
  return wasmPromise;
}

self.addEventListener('message', async (event) => {
  const {
    id, generation, jsUrl, wasmUrl, fnName,
    frame, fw, fh, tmpl, tw, th,
    method, brighten, relitBlur, masked, withHeatmap, withPreview,
  } = event.data;

  try {
    const wasm = await getWasm(jsUrl, wasmUrl);
    const fn = wasm[fnName];
    if (typeof fn !== 'function') {
      throw new Error(`cvg-live has no export "${fnName}": rebuild the wasm (bun run wasm) and hard-reload`);
    }
    const started = performance.now();
    const res = fn(frame, fw, fh, tmpl, tw, th, method, brighten, relitBlur, masked, withHeatmap, withPreview);
    try {
      const ms = Math.round(performance.now() - started);
      const match = {
        x: res.found_x(),
        y: res.found_y(),
        w: res.template_w(),
        h: res.template_h(),
        score: res.score(),
        scoreOx: res.score_ox(),
        scoreOy: res.score_oy(),
      };
      const search = res.search_rgba();
      const heatmap = res.heatmap_rgba();
      const transfers = [];
      if (search.byteLength > 0) transfers.push(search.buffer);
      if (heatmap.byteLength > 0) transfers.push(heatmap.buffer);
      self.postMessage({id, generation, ok: true, match, search, heatmap, ms}, transfers);
    } finally {
      res.free();
    }
  } catch (err) {
    const error = err instanceof Error ? err.message : String(err);
    self.postMessage({id, generation, ok: false, error});
  }
});
