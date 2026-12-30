import React, {useCallback, useEffect, useMemo, useRef, useState} from 'react';
import BrowserOnly from '@docusaurus/BrowserOnly';
import useBaseUrl from '@docusaurus/useBaseUrl';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import {pixelsOf} from './pixels';
import {InputFigure, RegionSpec, useRegion, withRegion} from './RegionOverlay';
import {SourceBar, useVideoSource} from './VideoSource';
import styles from './LiveExample.module.css';

/** A control above the pictures. With `options` it is a drop-down whose value is the option's index. */
export type Param = {
  name: string;
  label: string;
  value: number;
  min?: number;
  max?: number;
  step?: number;
  options?: string[];
};

type SampleOption = {
  file: string;
  label: string;
};

type Props = {
  /** Exported function of the `cvg-live` crate, called as `fn(pixels, [secondPixels,] width, height, ...params)`. */
  fn: string;
  /** Photo in `snippets/assets`, served from `/samples/`. */
  sample: string;
  /** Optional list of sample photos the reader can switch between (defaults to `sample` alone). */
  samples?: SampleOption[];
  /** Second photo for examples that combine two images; it is resized to the first one's size. */
  second?: string;
  params?: Param[];
  /** Optional independent controls for `alt.fn`; when omitted, `params` drives both. */
  altParams?: Param[];
  /** Initial state of the parameter sync toggle when `altParams` is provided. */
  defaultSynced?: boolean;
  /** Optional interactive rectangular region selector overlaid on the Input image, appended as (x, y, width, height). */
  selectableRegion?: RegionSpec;
  /** Caption of the output of `fn`; defaults to "Output". */
  label?: string;
  /** A second implementation of the same job (another crate), run on the same pixels and controls and drawn beside the first. */
  alt?: {fn: string; label: string};
  /** An exported function that returns text, called with the same arguments and shown under the pictures (numbers such as PSNR). */
  readout?: {fn: string; label: string};
  /** Optional second readout function for comparing metrics and timings side by side. */
  altReadout?: {fn: string; label: string};
  /** Offers a video file or the camera as the input, run frame by frame; the still picture stays the default. */
  video?: boolean;
};

type Wasm = Record<string, (...args: unknown[]) => Uint8Array & string>;
let wasmLoading: Promise<Wasm> | undefined;

/** `version` changes with every build, so a rebuilt bundle is never served from the browser cache. */
function loadWasm(base: string, version: string): Promise<Wasm> {
  wasmLoading ??= import(/* webpackIgnore: true */ `${base}wasm/cvg_live.js?v=${version}`).then(async (module) => {
    // The glue resolves the .wasm without our query, so it is given explicitly.
    await module.default({module_or_path: `${base}wasm/cvg_live_bg.wasm?v=${version}`});
    return module as Wasm;
  });
  return wasmLoading;
}

/** The pixels of a loaded picture, scaled like every input (or to the given size). */
const picture = (image: HTMLImageElement, size?: {width: number; height: number}) =>
  pixelsOf(image, {width: image.naturalWidth, height: image.naturalHeight}, size);

function loadImage(url: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const image = new Image();
    image.onload = () => resolve(image);
    image.onerror = () => reject(new Error(`cannot load ${url}`));
    image.src = url;
  });
}

function show(canvas: HTMLCanvasElement | null, data: ImageData) {
  if (!canvas) return;
  canvas.width = data.width;
  canvas.height = data.height;
  canvas.getContext('2d')!.putImageData(data, 0, 0);
}

type Pictures = {first: ImageData; other?: ImageData};

/** The sample photo(s), reloadable; `setPictures` swaps in the reader's own image. */
function useSamples(base: string, sample: string, second?: string) {
  const [pictures, setPictures] = useState<Pictures>();
  const [error, setError] = useState<string>();
  const reload = useCallback(async () => {
    try {
      const first = picture(await loadImage(`${base}samples/${sample}`));
      const other = second ? picture(await loadImage(`${base}samples/${second}`), first) : undefined;
      setPictures({first, other});
      setError(undefined);
    } catch (failure) {
      setError(String(failure));
    }
  }, [base, sample, second]);
  useEffect(() => {
    void reload();
  }, [reload]);
  return {pictures, setPictures, error, reload};
}

const bytes = (data: ImageData) => new Uint8Array(data.data.buffer);

/** How long one solution took, or why it could not run. */
type Outcome = {ms: number} | {error: string};
type Outcomes = {main?: Outcome; alt?: Outcome};
type ReadoutResult = {text: string; ms: number} | {error: string};
type Readouts = {main?: ReadoutResult; alt?: ReadoutResult};

const describe = (failure: unknown) => String(failure instanceof Error ? failure.message : failure);

/** What a wasm function is called with: the pictures' bytes, their size and the controls' values. */
type Call = {wasm: Wasm; images: Uint8Array[]; size: {width: number; height: number}; values: number[]};

const invoke = ({wasm, images, size, values}: Call, name: string) => wasm[name](...images, size.width, size.height, ...values);

/** Draws the result of one exported function and times it; a missing export or a failure is reported, not thrown. */
function runOne(call: Call, name: string, canvas: HTMLCanvasElement | null): Outcome {
  if (typeof call.wasm[name] !== 'function') {
    return {error: `cvg-live has no export "${name}": rebuild the wasm (bun run wasm) and hard-reload`};
  }
  try {
    const started = performance.now();
    show(canvas, new ImageData(new Uint8ClampedArray(invoke(call, name)), call.size.width, call.size.height));
    return {ms: Math.round(performance.now() - started)};
  } catch (failure) {
    return {error: `"${name}" failed: ${describe(failure)}`};
  }
}

/** Runs a text readout export and times it independently. */
function readoutOf(call: Call, name: string): ReadoutResult {
  if (typeof call.wasm[name] !== 'function') {
    return {error: `no export "${name}"`};
  }
  try {
    const started = performance.now();
    const text = String(invoke(call, name));
    return {text, ms: Math.round(performance.now() - started)};
  } catch (failure) {
    return {error: `"${name}" failed: ${describe(failure)}`};
  }
}

function evaluateRun(
  wasm: Wasm,
  pictures: Pictures,
  fn: string,
  extra: {altFn?: string; readoutFn?: string; altReadoutFn?: string},
  canvases: {input: HTMLCanvasElement | null; output: HTMLCanvasElement | null; altOutput: HTMLCanvasElement | null},
  mainValues: number[],
  altValues: number[],
) {
  const {first, other} = pictures;
  const images = other ? [bytes(first), bytes(other)] : [bytes(first)];
  const mainCall: Call = {wasm, images, size: first, values: mainValues};
  const altCall: Call = {wasm, images, size: first, values: altValues};
  show(canvases.input, first);
  return {
    outcomes: {
      main: runOne(mainCall, fn, canvases.output),
      alt: extra.altFn ? runOne(altCall, extra.altFn, canvases.altOutput) : undefined,
    },
    readouts: {
      main: extra.readoutFn ? readoutOf(mainCall, extra.readoutFn) : undefined,
      alt: extra.altReadoutFn ? readoutOf(altCall, extra.altReadoutFn) : undefined,
    },
  };
}

/** Runs the wasm function whenever the pictures or the controls change and draws both canvases, timing each one on its own. */
function useRun(
  base: string,
  version: string,
  fn: string,
  extra: {altFn?: string; readoutFn?: string; altReadoutFn?: string},
  pictures: Pictures | undefined,
  mainValues: number[],
  altValues: number[],
) {
  const input = useRef<HTMLCanvasElement>(null);
  const output = useRef<HTMLCanvasElement>(null);
  const altOutput = useRef<HTMLCanvasElement>(null);
  const [status, setStatus] = useState('Loading…');
  const [outcomes, setOutcomes] = useState<Outcomes>({});
  const [readouts, setReadouts] = useState<Readouts>({});
  useEffect(() => {
    if (!pictures) return;
    let cancelled = false;
    loadWasm(base, version)
      .then((wasm) => {
        if (cancelled) return;
        const next = evaluateRun(
          wasm,
          pictures,
          fn,
          extra,
          {input: input.current, output: output.current, altOutput: altOutput.current},
          mainValues,
          altValues,
        );
        setOutcomes(next.outcomes);
        setReadouts(next.readouts);
        setStatus('Computed in your browser');
      })
      .catch((failure) => setStatus(`Could not run the example: ${describe(failure)}`));
    return () => {
      cancelled = true;
    };
  }, [base, version, fn, extra.altFn, extra.readoutFn, extra.altReadoutFn, pictures, mainValues, altValues]);
  return {input, output, altOutput, status, outcomes, readouts};
}

/** The caption of one output with its own time (or the reason it did not run). */
function Caption({label, outcome}: {label: string; outcome?: Outcome}) {
  return (
    <figcaption>
      {label}
      {outcome && 'ms' in outcome && <span className={styles.timing}> · {outcome.ms} ms</span>}
      {outcome && 'error' in outcome && <span className={styles.failure}>{outcome.error}</span>}
    </figcaption>
  );
}

function Control({param, value, onChange}: {param: Param; value: number; onChange: (value: number) => void}) {
  const choose = (e: React.ChangeEvent<HTMLInputElement | HTMLSelectElement>) => onChange(Number(e.target.value));
  const field = param.options ? (
    <select value={value} onChange={choose}>
      {param.options.map((option, i) => (
        <option key={option} value={i}>
          {option}
        </option>
      ))}
    </select>
  ) : (
    <input type="range" min={param.min} max={param.max} step={param.step} value={value} onChange={choose} />
  );
  return (
    <label className={styles.control}>
      <span>
        {param.label}
        {!param.options && <strong> {value}</strong>}
      </span>
      {field}
    </label>
  );
}

function SamplePicker({
  samples,
  value,
  onChange,
}: {
  samples?: SampleOption[];
  value: string;
  onChange: (file: string) => void;
}) {
  if (!samples || samples.length <= 1) return null;
  return (
    <label className={styles.control}>
      <span>Sample image</span>
      <select value={value} onChange={(e) => onChange(e.target.value)}>
        {samples.map((s) => (
          <option key={s.file} value={s.file}>
            {s.label}
          </option>
        ))}
      </select>
    </label>
  );
}

function ControlRow({
  params,
  values,
  onChange,
  leading,
}: {
  params: Param[];
  values: number[];
  onChange: (i: number, v: number) => void;
  leading?: React.ReactNode;
}) {
  return (
    <div className={styles.controls}>
      {leading}
      {params.map((param, index) => (
        <Control key={param.name} param={param} value={values[index]} onChange={(v) => onChange(index, v)} />
      ))}
    </div>
  );
}

function ControlsSection({
  samples,
  activeSample,
  onSampleChange,
  params,
  altParams,
  label,
  alt,
  values,
  altValues,
  synced,
  onToggleSync,
  onChangeMain,
  onChangeAlt,
}: {
  samples?: SampleOption[];
  activeSample: string;
  onSampleChange: (file: string) => void;
  params: Param[];
  altParams?: Param[];
  label: string;
  alt?: {fn: string; label: string};
  values: number[];
  altValues: number[];
  synced: boolean;
  onToggleSync: (next: boolean) => void;
  onChangeMain: (i: number, v: number) => void;
  onChangeAlt: (i: number, v: number) => void;
}) {
  const picker = <SamplePicker samples={samples} value={activeSample} onChange={onSampleChange} />;
  const split = Boolean(altParams && alt);
  if (!split) {
    return <ControlRow params={params} values={values} onChange={onChangeMain} leading={picker} />;
  }
  return (
    <>
      <div className={styles.syncBar}>
        <label>
          <input type="checkbox" checked={synced} onChange={(e) => onToggleSync(e.target.checked)} /> Sync parameters
          between {label} and {alt!.label}
        </label>
      </div>
      {synced ? (
        <ControlRow params={params} values={values} onChange={onChangeMain} leading={picker} />
      ) : (
        <>
          {samples && samples.length > 1 && <div className={styles.controls}>{picker}</div>}
          <div className={styles.splitControls}>
            <div className={styles.controlGroup}>
              <div className={styles.groupTitle}>{label}</div>
              <ControlRow params={params} values={values} onChange={onChangeMain} />
            </div>
            <div className={styles.controlGroup}>
              <div className={styles.groupTitle}>{alt!.label}</div>
              <ControlRow params={altParams!} values={altValues} onChange={onChangeAlt} />
            </div>
          </div>
        </>
      )}
    </>
  );
}

function ReadoutBody({result}: {result?: ReadoutResult}) {
  if (!result) return <>…</>;
  if ('error' in result) return <span className={styles.failure}>{result.error}</span>;
  return <>{result.text}</>;
}

function ReadoutCard({label, result}: {label: string; result?: ReadoutResult}) {
  return (
    <div className={styles.readoutCard}>
      <div className={styles.readoutHeader}>
        <strong>{label}</strong>
        {result && 'ms' in result && <span className={styles.timing}> · {result.ms} ms</span>}
      </div>
      <div className={styles.readoutValue}>
        <ReadoutBody result={result} />
      </div>
    </div>
  );
}

function ReadoutCards({
  readoutSpec,
  altReadoutSpec,
  readouts,
}: {
  readoutSpec?: {fn: string; label: string};
  altReadoutSpec?: {fn: string; label: string};
  readouts: Readouts;
}) {
  if (!readoutSpec) return null;
  if (!altReadoutSpec) {
    const r = readouts.main;
    return (
      <p className={styles.readout}>
        <strong>{readoutSpec.label}:</strong> <ReadoutBody result={r} />
        {r && 'ms' in r && <span className={styles.timing}> · {r.ms} ms</span>}
      </p>
    );
  }
  return (
    <div className={styles.readoutGrid}>
      <ReadoutCard label={readoutSpec.label} result={readouts.main} />
      <ReadoutCard label={altReadoutSpec.label} result={readouts.alt} />
    </div>
  );
}

function Footer({status, second, onFile, onReset}: {status: string; second: boolean; onFile: (f?: File) => void; onReset: () => void}) {
  return (
    <div className={styles.footer}>
      <label className={styles.upload}>
        Use your own image
        <input type="file" accept="image/*" onChange={(e) => onFile(e.target.files?.[0])} />
      </label>
      {second ? <span>(the second picture stays the sample)</span> : null}
      <button type="button" onClick={onReset}>
        Back to the sample
      </button>
      <span className={styles.status}>{status}. Your image never leaves this page.</span>
    </div>
  );
}

function Live({
  fn,
  sample,
  samples,
  second,
  params = [],
  altParams,
  defaultSynced,
  selectableRegion,
  label = 'Output',
  alt,
  readout: readoutSpec,
  altReadout,
  video: offersVideo,
}: Props) {
  const base = useBaseUrl('/');
  const version = String(useDocusaurusContext().siteConfig.customFields?.buildTime ?? '');
  const [activeSample, setActiveSample] = useState(sample);
  const [values, setValues] = useState(params.map((p) => p.value));
  const [altValues, setAltValues] = useState((altParams ?? params).map((p) => p.value));
  const sameDefaults = Boolean(
    altParams &&
      params.length === altParams.length &&
      params.every((p, i) => p.value === altParams[i].value),
  );
  const [synced, setSynced] = useState(defaultSynced ?? sameDefaults);
  const {pictures, setPictures, error, reload} = useSamples(base, activeSample, second);
  const showFrame = useCallback((first: ImageData) => setPictures({first}), [setPictures]);
  const video = useVideoSource(showFrame);
  const backToImage = () => {
    video.stop();
    void reload();
  };
  const {region, setRegion, reset: resetRegion} = useRegion(pictures?.first, selectableRegion);
  const effectiveAltValues = altParams ? (synced ? values : altValues) : values;
  const runMainValues = useMemo(() => withRegion(values, region), [values, region]);
  const runAltValues = useMemo(() => withRegion(effectiveAltValues, region), [effectiveAltValues, region]);
  const {input, output, altOutput, status, outcomes, readouts} = useRun(
    base,
    version,
    fn,
    {altFn: alt?.fn, readoutFn: readoutSpec?.fn, altReadoutFn: altReadout?.fn},
    pictures,
    runMainValues,
    runAltValues,
  );

  const upload = async (file?: File) => {
    if (!file) return;
    const url = URL.createObjectURL(file);
    try {
      video.stop();
      setPictures({first: picture(await loadImage(url))});
    } finally {
      URL.revokeObjectURL(url);
    }
  };
  const changeMain = (index: number, value: number) =>
    setValues((current) => current.map((old, i) => (i === index ? value : old)));
  const changeAlt = (index: number, value: number) =>
    setAltValues((current) => current.map((old, i) => (i === index ? value : old)));
  const toggleSync = (next: boolean) => {
    setSynced(next);
    if (next) setAltValues(values);
  };

  return (
    <div className={styles.live}>
      <ControlsSection
        samples={samples}
        activeSample={activeSample}
        onSampleChange={setActiveSample}
        params={params}
        altParams={altParams}
        label={label}
        alt={alt}
        values={values}
        altValues={altValues}
        synced={synced}
        onToggleSync={toggleSync}
        onChangeMain={changeMain}
        onChangeAlt={changeAlt}
      />
      {offersVideo && <SourceBar video={video} onImage={backToImage} />}
      <div className={styles.pictures}>
        <InputFigure canvasRef={input} size={pictures?.first} region={region} onChange={setRegion} onReset={resetRegion} />
        <figure>
          <canvas ref={output} />
          <Caption label={label} outcome={outcomes.main} />
        </figure>
        {alt && (
          <figure>
            <canvas ref={altOutput} />
            <Caption label={alt.label} outcome={outcomes.alt} />
          </figure>
        )}
      </div>
      <ReadoutCards readoutSpec={readoutSpec} altReadoutSpec={altReadout} readouts={readouts} />
      <Footer status={error ?? status} second={Boolean(second)} onFile={(f) => void upload(f)} onReset={backToImage} />
    </div>
  );
}

export default function LiveExample(props: Props): React.ReactElement {
  return <BrowserOnly fallback={<p>Loading the live example…</p>}>{() => <Live {...props} />}</BrowserOnly>;
}
