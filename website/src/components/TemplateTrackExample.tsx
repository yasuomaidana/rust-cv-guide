import React, {useCallback, useEffect, useMemo, useRef, useState} from 'react';
import BrowserOnly from '@docusaurus/BrowserOnly';
import useBaseUrl from '@docusaurus/useBaseUrl';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import {pixelsOf} from './pixels';
import {RegionOverlay, useRegion} from './RegionOverlay';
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

function readImage(url: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const img = new Image();
    img.onload = () => resolve(img);
    img.onerror = () => reject(new Error(`cannot load ${url}`));
    img.src = url;
  });
}

function cloneFrame(frame: ImageData): ImageData {
  return new ImageData(new Uint8ClampedArray(frame.data), frame.width, frame.height);
}

function drawFrame(canvas: HTMLCanvasElement | null, data: ImageData) {
  if (!canvas) return;
  canvas.width = data.width;
  canvas.height = data.height;
  canvas.getContext('2d')!.putImageData(data, 0, 0);
}

function drawRgba(canvas: HTMLCanvasElement | null, rgba: Uint8Array, width: number, height: number) {
  drawFrame(canvas, new ImageData(new Uint8ClampedArray(rgba), width, height));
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

function Tracker({sample}: Props) {
  const base = useBaseUrl('/');
  const version = String(useDocusaurusContext().siteConfig.customFields?.buildTime ?? '');
  const [wasm, setWasm] = useState<Wasm>();
  const [method, setMethod] = useState(3);
  const [backend, setBackend] = useState(0);
  const [liveFrame, setLiveFrame] = useState<ImageData>();
  const [frozenFrame, setFrozenFrame] = useState<ImageData>();
  const [frozen, setFrozen] = useState(false);
  const [readout, setReadout] = useState('');
  const [ms, setMs] = useState<number>();
  const [status, setStatus] = useState('Loading…');
  const [error, setError] = useState<string>();

  const latestLiveRef = useRef<ImageData | undefined>(undefined);
  const templateCanvas = useRef<HTMLCanvasElement>(null);
  const matchCanvas = useRef<HTMLCanvasElement>(null);
  const mapCanvas = useRef<HTMLCanvasElement>(null);

  const {region, setRegion, reset: resetRegion} = useRegion(frozenFrame, TEMPLATE_SPEC);

  const applySample = useCallback(async () => {
    try {
      const img = await readImage(`${base}samples/${sample}`);
      const frame = pixelsOf(img, {width: img.naturalWidth, height: img.naturalHeight});
      latestLiveRef.current = frame;
      setLiveFrame(frame);
      setFrozenFrame(cloneFrame(frame));
      setFrozen(false);
      setError(undefined);
    } catch (failure) {
      setError(String(failure));
    }
  }, [base, sample]);

  useEffect(() => {
    void applySample();
  }, [applySample]);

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

  const onFrame = useCallback((frame: ImageData) => {
    latestLiveRef.current = frame;
    setLiveFrame(frame);
  }, []);

  const video = useVideoSource(onFrame);

  const backToImage = () => {
    video.stop();
    void applySample();
  };

  const freezeCurrent = useCallback(() => {
    video.pause();
    if (latestLiveRef.current) {
      setFrozenFrame(cloneFrame(latestLiveRef.current));
    }
    setFrozen(true);
  }, [video]);

  const resumeTracking = () => {
    setFrozen(false);
    video.resume();
  };

  const useCurrentFrame = () => {
    if (latestLiveRef.current) {
      setFrozenFrame(cloneFrame(latestLiveRef.current));
    }
  };

  const handleTemplatePointerDown = () => {
    if (video.source !== 'image' && video.playing) {
      freezeCurrent();
    }
  };

  const uploadImage = async (file?: File) => {
    if (!file) return;
    const url = URL.createObjectURL(file);
    try {
      video.stop();
      const img = await readImage(url);
      const frame = pixelsOf(img, {width: img.naturalWidth, height: img.naturalHeight});
      latestLiveRef.current = frame;
      setLiveFrame(frame);
      setFrozenFrame(cloneFrame(frame));
      setFrozen(false);
    } finally {
      URL.revokeObjectURL(url);
    }
  };

  useEffect(() => {
    if (frozenFrame) drawFrame(templateCanvas.current, frozenFrame);
  }, [frozenFrame]);

  const template = useMemo(() => {
    if (!frozenFrame || !region) return undefined;
    const offscreen = document.createElement('canvas');
    offscreen.width = region.width;
    offscreen.height = region.height;
    const ctx = offscreen.getContext('2d')!;
    ctx.putImageData(frozenFrame, -region.x, -region.y);
    const cropped = ctx.getImageData(0, 0, region.width, region.height);
    return {
      bytes: new Uint8Array(cropped.data.buffer),
      width: cropped.width,
      height: cropped.height,
    };
  }, [frozenFrame, region]);

  useEffect(() => {
    if (!wasm || !liveFrame || !template) return;
    if (typeof wasm.track_template_frame !== 'function') {
      setError('cvg-live has no export "track_template_frame": rebuild the wasm (bun run wasm) and hard-reload');
      return;
    }
    const started = performance.now();
    try {
      const res = wasm.track_template_frame(
        new Uint8Array(liveFrame.data.buffer),
        liveFrame.width,
        liveFrame.height,
        template.bytes,
        template.width,
        template.height,
        method,
        backend,
      ) as unknown as TemplateTrackResult;
      try {
        drawRgba(matchCanvas.current, res.overlay(), liveFrame.width, liveFrame.height);
        drawRgba(mapCanvas.current, res.heatmap(), liveFrame.width, liveFrame.height);
        setReadout(res.readout());
        setMs(Math.round(performance.now() - started));
        setError(undefined);
      } finally {
        res.free();
      }
    } catch (failure) {
      setError(`"track_template_frame" failed: ${failure instanceof Error ? failure.message : String(failure)}`);
    }
  }, [wasm, liveFrame, template, method, backend]);

  const isStreaming = video.source !== 'image';
  const showResume = isStreaming && (frozen || !video.playing);

  return (
    <div className={styles.live}>
      <div className={styles.controls}>
        <TrackSelect label="Method" options={METHOD_OPTIONS} value={method} onChange={setMethod} />
        <TrackSelect label="Backend" options={BACKEND_OPTIONS} value={backend} onChange={setBackend} />
      </div>
      <SourceBar video={video} onImage={backToImage} />
      {isStreaming && (
        <div className={styles.trackActions}>
          {showResume ? (
            <button type="button" className={styles.trackPrimary} onClick={resumeTracking}>
              Resume live tracking
            </button>
          ) : (
            <button type="button" className={styles.trackPrimary} onClick={freezeCurrent}>
              Freeze frame to select template
            </button>
          )}
          <button type="button" onClick={useCurrentFrame}>
            Use current frame as template
          </button>
          {frozen && <span className={styles.trackStatus}>Frame frozen — drag a box on the template panel</span>}
        </div>
      )}
      <div className={styles.pictures}>
        <figure onPointerDownCapture={handleTemplatePointerDown}>
          {frozenFrame && region ? (
            <RegionOverlay size={frozenFrame} region={region} onChange={setRegion} onReset={resetRegion}>
              <canvas ref={templateCanvas} />
            </RegionOverlay>
          ) : (
            <canvas ref={templateCanvas} />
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
      {readout && (
        <p className={styles.readout}>
          <strong>Track:</strong> {readout}
          {ms !== undefined && <span className={styles.timing}> · {ms} ms</span>}
        </p>
      )}
      <div className={styles.footer}>
        <label className={styles.upload}>
          Use your own image
          <input type="file" accept="image/*" onChange={(e) => void uploadImage(e.target.files?.[0])} />
        </label>
        <button type="button" onClick={backToImage}>
          Back to the sample
        </button>
        <span className={styles.status}>{status}. Your video and camera never leave this page.</span>
      </div>
    </div>
  );
}

export default function TemplateTrackExample(props: Props): React.ReactElement {
  return <BrowserOnly fallback={<p>Loading the live example…</p>}>{() => <Tracker {...props} />}</BrowserOnly>;
}
