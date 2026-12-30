export type Wasm = Record<string, (...args: unknown[]) => Uint8Array & string>;

let wasmLoading: Promise<Wasm> | undefined;

/** `version` changes with every build, so a rebuilt bundle is never served from the browser cache. */
export function loadWasm(base: string, version: string): Promise<Wasm> {
  wasmLoading ??= import(/* webpackIgnore: true */ `${base}wasm/cvg_live.js?v=${version}`).then(async (module) => {
    // The glue resolves the .wasm without our query, so it is given explicitly.
    await module.default({module_or_path: `${base}wasm/cvg_live_bg.wasm?v=${version}`});
    return module as Wasm;
  });
  return wasmLoading;
}
