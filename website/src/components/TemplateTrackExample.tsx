import React, {useCallback, useEffect, useId, useMemo, useRef, useState} from 'react';
import BrowserOnly from '@docusaurus/BrowserOnly';
import useBaseUrl from '@docusaurus/useBaseUrl';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import {cloneFrame, imageDataFromBytes, loadImage, picture, show} from './pixels';
import {Region, RegionOverlay, useRegion} from './RegionOverlay';
import {SourceBar, useVideoSource} from './VideoSource';
import {useBusyTracker, useInView} from './viewport';
import {runTrackWasm, type TrackOutcome} from './wasm';
import styles from './LiveExample.module.css';

const METHOD_OPTIONS = [
  'Squared error',
  'Squared error (normalised)',
  'Cross-correlation',
  'Cross-correlation (normalised)',
];
const BACKEND_OPTIONS = ['oxipix (FFT, fast)', 'image + imageproc'];
const TEMPLATE_SPEC = {width: 48, height: 48};

type Props = {
  /** Sample photo in `snippets/assets`, served from `/samples/`. */
  sample: string;
};

type TemplatePatch = {bytes: Uint8Array; width: number; height: number};

function cropTemplate(frame?: ImageData, region?: Region): TemplatePatch | undefined {
  if (!frame || !region) return undefined;
  const {x, y, width, height} = region;
  const src = frame.data;
  const srcStride = frame.width * 4;
  const rowBytes = width * 4;
  const out = new Uint8Array(rowBytes * height);
  for (let row = 0; row < height; row++) {
    const start = (y + row) * srcStride + x * 4;
    out.set(src.subarray(start, start + rowBytes), row * rowBytes);
  }
  return {bytes: out, width, height};
}

function applyTrackResult(
  res: Exclude<TrackOutcome, {superseded: true}>,
  frame: ImageData,
  matchCanvas: HTMLCanvasElement | null,
  mapCanvas: HTMLCanvasElement | null,
  setReadout: (text: string) => void,
  setMs: (ms?: number) => void,
  setError: (err?: string) => void,
  setStatus: (s: string) => void,
) {
  if (res.error) {
    setError(res.error);
    return;
  }
  if (res.overlay) show(matchCanvas, imageDataFromBytes(res.overlay, frame.width, frame.height));
  if (res.heatmap) show(mapCanvas, imageDataFromBytes(res.heatmap, frame.width, frame.height));
  setReadout(res.readout ?? '');
  setMs(res.ms);
  setError(undefined);
  setStatus('Computed in your browser');
}

function useFrameMatch({
  slot,
  base,
  version,
  liveFrame,
  template,
  method,
  backend,
  trackBusy,
}: {
  slot: string;
  base: string;
  version: string;
  liveFrame: ImageData | undefined;
  template: TemplatePatch | undefined;
  method: number;
  backend: number;
  trackBusy: (delta: number) => void;
}) {
  const matchCanvas = useRef<HTMLCanvasElement>(null);
  const mapCanvas = useRef<HTMLCanvasElement>(null);
  const [readout, setReadout] = useState('');
  const [ms, setMs] = useState<number>();
  const [error, setError] = useState<string>();
  const [status, setStatus] = useState('Loading…');

  useEffect(() => {
    if (!liveFrame || !template) return;
    let cancelled = false;
    trackBusy(1);
    const args = [
      new Uint8Array(liveFrame.data.buffer),
      liveFrame.width,
      liveFrame.height,
      template.bytes,
      template.width,
      template.height,
      method,
      backend,
    ];
    runTrackWasm(slot, base, version, args)
      .then((res) => {
        if (cancelled || res.superseded) return;
        applyTrackResult(res, liveFrame, matchCanvas.current, mapCanvas.current, setReadout, setMs, setError, setStatus);
      })
      .finally(() => trackBusy(-1));
    return () => {
      cancelled = true;
    };
  }, [slot, base, version, liveFrame, template, method, backend, trackBusy]);

  return {matchCanvas, mapCanvas, readout, ms, error, status};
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

function TrackReadout({readout, ms}: {readout: string; ms?: number}) {
  if (!readout) return null;
  return (
    <p className={styles.readout}>
      <strong>Track:</strong> {readout}
      {ms !== undefined && <span className={styles.timing}> · {ms} ms</span>}
    </p>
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
  const id = useId();
  const containerRef = useRef<HTMLDivElement>(null);
  const {inView, hasEntered} = useInView(containerRef);
  const {busyRef, trackBusy} = useBusyTracker();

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
    if (hasEntered) void applySample();
  }, [hasEntered, applySample]);

  useEffect(() => {
    if (frozenFrame) show(templateCanvas.current, frozenFrame);
  }, [frozenFrame]);

  const onFrame = useCallback((frame: ImageData) => {
    latestLiveRef.current = frame;
    setLiveFrame(frame);
  }, []);
  const video = useVideoSource(onFrame, {active: inView, busyRef});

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
  const {matchCanvas, mapCanvas, readout, ms, error, status} = useFrameMatch({
    slot: `track-${id}`,
    base,
    version,
    liveFrame,
    template,
    method,
    backend,
    trackBusy,
  });
  const isStreaming = video.source !== 'image';

  return (
    <div ref={containerRef} className={styles.live}>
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
      <TrackReadout readout={readout} ms={ms} />
      <TrackFooter status={status} onUpload={(f) => void uploadImage(f)} onReset={backToImage} />
    </div>
  );
}

export default function TemplateTrackExample(props: Props): React.ReactElement {
  return <BrowserOnly fallback={<p>Loading the live example…</p>}>{() => <Tracker {...props} />}</BrowserOnly>;
}
