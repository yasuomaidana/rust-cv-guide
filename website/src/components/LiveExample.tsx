import React, {useCallback, useEffect, useId, useMemo, useRef, useState} from 'react';
import BrowserOnly from '@docusaurus/BrowserOnly';
import useBaseUrl from '@docusaurus/useBaseUrl';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import {
  Caption,
  ControlsSection,
  Footer,
  ReadoutCards,
  type Outcome,
  type Param,
  type ReadoutResult,
  type SampleOption,
} from './LiveControls';
import {imageDataFromBytes, loadImage, picture, show} from './pixels';
import {InputFigure, RegionSpec, useRegion, withRegion} from './RegionOverlay';
import {SourceBar, useVideoSource} from './VideoSource';
import {useBusyTracker, useInView} from './viewport';
import {runSlotWasm, type SlotOutcome} from './wasm';
import styles from './LiveExample.module.css';

export type {Param};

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

type Pictures = {first: ImageData; other?: ImageData};

/** The sample photo(s), loaded lazily once near the viewport and reloadable on reset. */
function useSamples(base: string, sample: string, second: string | undefined, enabled: boolean) {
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
    if (enabled) void reload();
  }, [enabled, reload]);
  return {pictures, setPictures, error, reload};
}

const bytes = (data: ImageData) => new Uint8Array(data.data.buffer);

function applySlotResult(
  result: Exclude<SlotOutcome, {superseded: true}>,
  canvas: HTMLCanvasElement | null,
  size: {width: number; height: number},
  setOutcome: (o?: Outcome) => void,
  setReadout: (r?: ReadoutResult) => void,
) {
  if (result.imageError) {
    setOutcome({error: result.imageError});
  } else if (result.image) {
    show(canvas, imageDataFromBytes(result.image, size.width, size.height));
    setOutcome({ms: result.imageMs ?? 0});
  }
  if (result.readoutError) {
    setReadout({error: result.readoutError});
  } else if (result.readoutText !== undefined) {
    setReadout({text: result.readoutText, ms: result.readoutMs ?? 0});
  }
}

/** Runs one panel (image + optional readout) in the Web Worker whenever its own inputs change. */
function useSlotRun({
  slot,
  base,
  version,
  fn,
  readoutFn,
  pictures,
  values,
  ready,
  trackBusy,
}: {
  slot: string;
  base: string;
  version: string;
  fn?: string;
  readoutFn?: string;
  pictures: Pictures | undefined;
  values: number[];
  ready: boolean;
  trackBusy: (delta: number) => void;
}) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [outcome, setOutcome] = useState<Outcome>();
  const [readout, setReadout] = useState<ReadoutResult>();
  const [status, setStatus] = useState('Loading…');

  useEffect(() => {
    if (!ready || !pictures || (!fn && !readoutFn)) return;
    let cancelled = false;
    const {first, other} = pictures;
    const images = other ? [bytes(first), bytes(other)] : [bytes(first)];
    const args = [...images, first.width, first.height, ...values];
    trackBusy(1);
    runSlotWasm(slot, base, version, {fn, args, readoutFn, readoutArgs: args})
      .then((res) => {
        if (cancelled || res.superseded) return;
        applySlotResult(res, canvas.current, first, setOutcome, setReadout);
        setStatus('Computed in your browser');
      })
      .finally(() => trackBusy(-1));
    return () => {
      cancelled = true;
    };
  }, [slot, base, version, fn, readoutFn, pictures, values, ready, trackBusy]);

  return {canvas, outcome, readout, status};
}

function altDefaultsMatch(params: Param[], altParams?: Param[]): boolean {
  return Boolean(
    altParams && params.length === altParams.length && params.every((p, i) => p.value === altParams[i].value),
  );
}

function useLiveParams(params: Param[], altParams?: Param[], defaultSynced?: boolean) {
  const [values, setValues] = useState(() => params.map((p) => p.value));
  const [altValues, setAltValues] = useState(() => (altParams ?? params).map((p) => p.value));
  const [synced, setSynced] = useState(() => defaultSynced ?? altDefaultsMatch(params, altParams));
  const effectiveAltValues = altParams ? (synced ? values : altValues) : values;
  const changeMain = (index: number, value: number) =>
    setValues((current) => current.map((old, i) => (i === index ? value : old)));
  const changeAlt = (index: number, value: number) =>
    setAltValues((current) => current.map((old, i) => (i === index ? value : old)));
  const toggleSync = (next: boolean) => {
    setSynced(next);
    if (next) setAltValues(values);
  };
  return {values, altValues, effectiveAltValues, synced, changeMain, changeAlt, toggleSync};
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
  const id = useId();
  const containerRef = useRef<HTMLDivElement>(null);
  const {inView, hasEntered} = useInView(containerRef);
  const {busyRef, trackBusy} = useBusyTracker();

  const [activeSample, setActiveSample] = useState(sample);
  const state = useLiveParams(params, altParams, defaultSynced);

  const {pictures, setPictures, error, reload} = useSamples(base, activeSample, second, hasEntered);
  const showFrame = useCallback((first: ImageData) => setPictures({first}), [setPictures]);
  const video = useVideoSource(showFrame, {active: inView, busyRef});
  const backToImage = () => {
    video.stop();
    void reload();
  };

  const inputCanvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    if (pictures) show(inputCanvas.current, pictures.first);
  }, [pictures]);

  const {region, setRegion, reset: resetRegion} = useRegion(pictures?.first, selectableRegion);
  const runMainValues = useMemo(() => withRegion(state.values, region), [state.values, region]);
  const runAltValues = useMemo(() => withRegion(state.effectiveAltValues, region), [state.effectiveAltValues, region]);
  const ready = Boolean(hasEntered && pictures && (!selectableRegion || region));

  const mainRun = useSlotRun({
    slot: `${id}-main`,
    base,
    version,
    fn,
    readoutFn: readoutSpec?.fn,
    pictures,
    values: runMainValues,
    ready,
    trackBusy,
  });
  const altRun = useSlotRun({
    slot: `${id}-alt`,
    base,
    version,
    fn: alt?.fn,
    readoutFn: altReadout?.fn,
    pictures,
    values: runAltValues,
    ready: ready && Boolean(alt?.fn || altReadout?.fn),
    trackBusy,
  });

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

  return (
    <div ref={containerRef} className={styles.live}>
      <ControlsSection
        samples={samples}
        activeSample={activeSample}
        onSampleChange={setActiveSample}
        params={params}
        altParams={altParams}
        label={label}
        alt={alt}
        values={state.values}
        altValues={state.altValues}
        synced={state.synced}
        onToggleSync={state.toggleSync}
        onChangeMain={state.changeMain}
        onChangeAlt={state.changeAlt}
      />
      {offersVideo && <SourceBar video={video} onImage={backToImage} />}
      <div className={styles.pictures}>
        <InputFigure canvasRef={inputCanvas} size={pictures?.first} region={region} onChange={setRegion} onReset={resetRegion} />
        <figure>
          <canvas ref={mainRun.canvas} />
          <Caption label={label} outcome={mainRun.outcome} />
        </figure>
        {alt && (
          <figure>
            <canvas ref={altRun.canvas} />
            <Caption label={alt.label} outcome={altRun.outcome} />
          </figure>
        )}
      </div>
      <ReadoutCards
        readoutSpec={readoutSpec}
        altReadoutSpec={altReadout}
        mainReadout={mainRun.readout}
        altReadout={altRun.readout}
      />
      <Footer status={error ?? mainRun.status} second={Boolean(second)} onFile={(f) => void upload(f)} onReset={backToImage} />
    </div>
  );
}

export default function LiveExample(props: Props): React.ReactElement {
  return <BrowserOnly fallback={<p>Loading the live example…</p>}>{() => <Live {...props} />}</BrowserOnly>;
}
