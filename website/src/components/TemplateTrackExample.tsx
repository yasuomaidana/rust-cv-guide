import React, {useCallback, useEffect, useMemo, useRef, useState} from 'react';
import BrowserOnly from '@docusaurus/BrowserOnly';
import useBaseUrl from '@docusaurus/useBaseUrl';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import {cloneFrame, loadImage, picture, show} from './pixels';
import {Region, RegionOverlay, useRegion} from './RegionOverlay';
import {SourceBar, useVideoSource} from './VideoSource';
import {loadWasm, type Wasm} from './wasm';
import styles from './LiveExample.module.css';

const METHOD_OPTIONS = [
  'Squared error',
  'Squared error (normalised)',
  'Cross-correlation',
  'Cross-correlation (normalised)',
];
const BACKEND_OPTIONS = ['oxipix (FFT, fast)', 'image + imageproc'];
const TEMPLATE_SPEC = {width: 48, height: 48};

interface TemplateTrackResult {
  overlay(): Uint8Array;
  heatmap(): Uint8Array;
  readout(): string;
  free(): void;
}

type Props = {
  /** Sample photo in `snippets/assets`, served from `/samples/`. */
  sample: string;
};

type TemplatePatch = {bytes: Uint8Array; width: number; height: number};

function drawRgba(canvas: HTMLCanvasElement | null, rgba: Uint8Array, width: number, height: number) {
  show(canvas, new ImageData(new Uint8ClampedArray(rgba), width, height));
}

function errorMessage(failure: unknown): string {
  return failure instanceof Error ? failure.message : String(failure);
}

function cropTemplate(frame?: ImageData, region?: Region): TemplatePatch | undefined {
  if (!frame || !region) return undefined;
  const offscreen = document.createElement('canvas');
  offscreen.width = region.width;
  offscreen.height = region.height;
  const ctx = offscreen.getContext('2d')!;
  ctx.putImageData(frame, -region.x, -region.y);
  const cropped = ctx.getImageData(0, 0, region.width, region.height);
  return {bytes: new Uint8Array(cropped.data.buffer), width: cropped.width, height: cropped.height};
}

function useTrackerWasm(base: string, version: string) {
  const [wasm, setWasm] = useState<Wasm>();
  const [status, setStatus] = useState('Loading…');
  useEffect(() => {
    let cancelled = false;
    loadWasm(base, version)
      .then((mod) => {
        if (cancelled) return;
        setWasm(mod);
        setStatus('Computed in your browser');
      })
      .catch((failure) => setStatus(`Could not load WebAssembly: ${String(failure)}`));
    return () => {
      cancelled = true;
    };
  }, [base, version]);
  return {wasm, status};
}

function runTrackCall(
  wasm: Wasm,
  frame: ImageData,
  template: TemplatePatch,
  method: number,
  backend: number,
  matchCanvas: HTMLCanvasElement | null,
  mapCanvas: HTMLCanvasElement | null,
): {readout: string; ms: number} {
  const started = performance.now();
  const res = wasm.track_template_frame(
    new Uint8Array(frame.data.buffer),
    frame.width,
    frame.height,
    template.bytes,
    template.width,
    template.height,
    method,
    backend,
  ) as unknown as TemplateTrackResult;
  try {
    drawRgba(matchCanvas, res.overlay(), frame.width, frame.height);
    drawRgba(mapCanvas, res.heatmap(), frame.width, frame.height);
    return {readout: res.readout(), ms: Math.round(performance.now() - started)};
  } finally {
    res.free();
  }
}

function useFrameMatch(
  wasm: Wasm | undefined,
  liveFrame: ImageData | undefined,
  template: TemplatePatch | undefined,
  method: number,
  backend: number,
) {
  const matchCanvas = useRef<HTMLCanvasElement>(null);
  const mapCanvas = useRef<HTMLCanvasElement>(null);
  const [readout, setReadout] = useState('');
  const [ms, setMs] = useState<number>();
  const [error, setError] = useState<string>();

  useEffect(() => {
    if (!wasm || !liveFrame || !template) return;
    if (typeof wasm.track_template_frame !== 'function') {
      setError('cvg-live has no export "track_template_frame": rebuild the wasm (bun run wasm) and hard-reload');
      return;
    }
    try {
      const next = runTrackCall(wasm, liveFrame, template, method, backend, matchCanvas.current, mapCanvas.current);
      setReadout(next.readout);
      setMs(next.ms);
      setError(undefined);
    } catch (failure) {
      setError(`"track_template_frame" failed: ${errorMessage(failure)}`);
    }
  }, [wasm, liveFrame, template, method, backend]);

  return {matchCanvas, mapCanvas, readout, ms, error};
}

function TrackSelect({
  label,
  options,
  value,
  onChange,
}: {
  label: string;
  options: string[];
  value: number;
  onChange: (next: number) => void;
}) {
  return (
    <label className={styles.control}>
      <span>{label}</span>
      <select value={value} onChange={(e) => onChange(Number(e.target.value))}>
        {options.map((opt, idx) => (
          <option key={opt} value={idx}>
            {opt}
          </option>
        ))}
      </select>
    </label>
  );
}

function TrackActionBar({
  visible,
  showResume,
  frozen,
  onFreeze,
  onResume,
  onUseCurrent,
}: {
  visible: boolean;
  showResume: boolean;
  frozen: boolean;
  onFreeze: () => void;
  onResume: () => void;
  onUseCurrent: () => void;
}) {
  if (!visible) return null;
  const label = showResume ? 'Resume live tracking' : 'Freeze frame to select template';
  const action = showResume ? onResume : onFreeze;
  return (
    <div className={styles.trackActions}>
      <button type="button" className={styles.trackPrimary} onClick={action}>
        {label}
      </button>
      <button type="button" onClick={onUseCurrent}>
        Use current frame as template
      </button>
      {frozen && <span className={styles.trackStatus}>Frame frozen — drag a box on the template panel</span>}
    </div>
  );
}

function TrackPanels({
  templateCanvas,
  matchCanvas,
  mapCanvas,
  frozenFrame,
  region,
  onRegionChange,
  onRegionReset,
  onTemplatePointerDown,
  ms,
  error,
}: {
  templateCanvas: React.RefObject<HTMLCanvasElement | null>;
  matchCanvas: React.RefObject<HTMLCanvasElement | null>;
  mapCanvas: React.RefObject<HTMLCanvasElement | null>;
  frozenFrame?: ImageData;
  region?: Region;
  onRegionChange: (next: Region) => void;
  onRegionReset: () => void;
  onTemplatePointerDown: () => void;
  ms?: number;
  error?: string;
}) {
  const canvas = <canvas ref={templateCanvas} />;
  return (
    <div className={styles.pictures}>
      <figure onPointerDownCapture={onTemplatePointerDown}>
        {frozenFrame && region ? (
          <RegionOverlay size={frozenFrame} region={region} onChange={onRegionChange} onReset={onRegionReset}>
            {canvas}
          </RegionOverlay>
        ) : (
          canvas
        )}
        <figcaption>Template frame (drag to select)</figcaption>
      </figure>
      <figure>
        <canvas ref={matchCanvas} />
        <figcaption>
          Live match (red = match, inset = template)
          {ms !== undefined && <span className={styles.timing}> · {ms} ms</span>}
          {error && <span className={styles.failure}>{error}</span>}
        </figcaption>
      </figure>
      <figure>
        <canvas ref={mapCanvas} />
        <figcaption>Match score map (bright = best)</figcaption>
      </figure>
    </div>
  );
}

function TrackFooter({
  status,
  onUpload,
  onReset,
}: {
  status: string;
  onUpload: (file?: File) => void;
  onReset: () => void;
}) {
  return (
    <div className={styles.footer}>
      <label className={styles.upload}>
        Use your own image
        <input type="file" accept="image/*" onChange={(e) => onUpload(e.target.files?.[0])} />
      </label>
      <button type="button" onClick={onReset}>
        Back to the sample
      </button>
      <span className={styles.status}>{status}. Your video and camera never leave this page.</span>
    </div>
  );
}

function Tracker({sample}: Props) {
  const base = useBaseUrl('/');
  const version = String(useDocusaurusContext().siteConfig.customFields?.buildTime ?? '');
  const {wasm, status} = useTrackerWasm(base, version);
  const [method, setMethod] = useState(3);
  const [backend, setBackend] = useState(0);
  const [liveFrame, setLiveFrame] = useState<ImageData>();
  const [frozenFrame, setFrozenFrame] = useState<ImageData>();
  const [frozen, setFrozen] = useState(false);
  const [loadError, setLoadError] = useState<string>();

  const latestLiveRef = useRef<ImageData | undefined>(undefined);
  const templateCanvas = useRef<HTMLCanvasElement>(null);
  const {region, setRegion, reset: resetRegion} = useRegion(frozenFrame, TEMPLATE_SPEC);

  const setStillFrame = useCallback((frame: ImageData) => {
    latestLiveRef.current = frame;
    setLiveFrame(frame);
    setFrozenFrame(cloneFrame(frame));
    setFrozen(false);
  }, []);

  const applySample = useCallback(async () => {
    try {
      setStillFrame(picture(await loadImage(`${base}samples/${sample}`)));
      setLoadError(undefined);
    } catch (failure) {
      setLoadError(String(failure));
    }
  }, [base, sample, setStillFrame]);

  useEffect(() => {
    void applySample();
  }, [applySample]);

  useEffect(() => {
    if (frozenFrame) show(templateCanvas.current, frozenFrame);
  }, [frozenFrame]);

  const onFrame = useCallback((frame: ImageData) => {
    latestLiveRef.current = frame;
    setLiveFrame(frame);
  }, []);
  const video = useVideoSource(onFrame);

  const backToImage = () => {
    video.stop();
    void applySample();
  };
  const freezeCurrent = () => {
    video.pause();
    if (latestLiveRef.current) setFrozenFrame(cloneFrame(latestLiveRef.current));
    setFrozen(true);
  };
  const uploadImage = async (file?: File) => {
    if (!file) return;
    const url = URL.createObjectURL(file);
    try {
      video.stop();
      setStillFrame(picture(await loadImage(url)));
    } finally {
      URL.revokeObjectURL(url);
    }
  };

  const template = useMemo(() => cropTemplate(frozenFrame, region), [frozenFrame, region]);
  const {matchCanvas, mapCanvas, readout, ms, error} = useFrameMatch(wasm, liveFrame, template, method, backend);
  const isStreaming = video.source !== 'image';

  return (
    <div className={styles.live}>
      <div className={styles.controls}>
        <TrackSelect label="Method" options={METHOD_OPTIONS} value={method} onChange={setMethod} />
        <TrackSelect label="Backend" options={BACKEND_OPTIONS} value={backend} onChange={setBackend} />
      </div>
      <SourceBar video={video} onImage={backToImage} />
      <TrackActionBar
        visible={isStreaming}
        showResume={isStreaming && (frozen || !video.playing)}
        frozen={frozen}
        onFreeze={freezeCurrent}
        onResume={() => {
          setFrozen(false);
          video.resume();
        }}
        onUseCurrent={() => latestLiveRef.current && setFrozenFrame(cloneFrame(latestLiveRef.current))}
      />
      <TrackPanels
        templateCanvas={templateCanvas}
        matchCanvas={matchCanvas}
        mapCanvas={mapCanvas}
        frozenFrame={frozenFrame}
        region={region}
        onRegionChange={setRegion}
        onRegionReset={resetRegion}
        onTemplatePointerDown={() => isStreaming && video.playing && freezeCurrent()}
        ms={ms}
        error={loadError ?? error}
      />
      {readout && (
        <p className={styles.readout}>
          <strong>Track:</strong> {readout}
          {ms !== undefined && <span className={styles.timing}> · {ms} ms</span>}
        </p>
      )}
      <TrackFooter status={status} onUpload={(f) => void uploadImage(f)} onReset={backToImage} />
    </div>
  );
}

export default function TemplateTrackExample(props: Props): React.ReactElement {
  return <BrowserOnly fallback={<p>Loading the live example…</p>}>{() => <Tracker {...props} />}</BrowserOnly>;
}
