import React, {useCallback, useEffect, useMemo, useRef, useState} from 'react';
import BrowserOnly from '@docusaurus/BrowserOnly';
import useBaseUrl from '@docusaurus/useBaseUrl';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import {cloneFrame, loadImage, picture, show} from './pixels';
import {Region, RegionOverlay, useRegion} from './RegionOverlay';
import {
  applyWorkerReplyToState,
  type BackendRun,
  buildWorkerUrl,
  cropTemplate,
  type DrawState,
  formatRun,
  formatTiming,
  nextIpState,
  redrawCanvases,
  runOxipixPass,
  type RunState,
  type TemplatePatch,
  TemplateWorkerClient,
} from './templateWorkerClient';
import {SourceBar, useVideoSource} from './VideoSource';
import {loadWasm, type Wasm} from './wasm';
import styles from './LiveExample.module.css';

const METHOD_OPTIONS = [
  'Squared error',
  'Squared error (normalised)',
  'Cross-correlation',
  'Cross-correlation (normalised)',
];
const MASK_OPTIONS = ['Full rectangle', 'Circular mask'];
const TEMPLATE_SPEC = {width: 40, height: 40};
const STILL_DEFAULT_BRIGHTEN = 50;

type SampleChoice = {file: string; label: string};
type Props = {
  /** WASM export for `image + imageproc` template matching (runs in Web Worker). */
  fn: string;
  /** WASM export for `oxipix` FFT template matching (runs synchronously on main thread). */
  alt: {fn: string; label?: string};
  /** Default sample photo in `snippets/assets`, served from `/samples/`. */
  sample: string;
  /** Optional list of sample photos shown in a selector. */
  samples?: SampleChoice[];
};

type MatchDeps = {
  base: string;
  version: string;
  wasm?: Wasm;
  ipFn: string;
  oxiFn: string;
  liveFrame?: ImageData;
  frozenFrame?: ImageData;
  template?: TemplatePatch;
  region?: Region;
  method: number;
  brighten: number;
  masked: number;
  useOxi: boolean;
  useIp: boolean;
  isStreaming: boolean;
};

function useTrackerWasm(base: string, version: string) {
  const [wasm, setWasm] = useState<Wasm>();
  const [status, setStatus] = useState('Loading…');
  useEffect(() => {
    let cancelled = false;
    loadWasm(base, version)
      .then((mod) => !cancelled && (setWasm(mod), setStatus('Computed in your browser')))
      .catch((failure) => setStatus(`Could not load WebAssembly: ${String(failure)}`));
    return () => {
      cancelled = true;
    };
  }, [base, version]);
  return {wasm, status};
}

function useMediaState(base: string, sample: string, onBrightnessDefault: (val: number) => void) {
  const [selectedSample, setSelectedSample] = useState(sample);
  const [liveFrame, setLiveFrame] = useState<ImageData>();
  const [frozenFrame, setFrozenFrame] = useState<ImageData>();
  const [frozen, setFrozen] = useState(false);
  const [loadError, setLoadError] = useState<string>();
  const latestLiveRef = useRef<ImageData | undefined>(undefined);
  const prevStreaming = useRef(false);

  const setStillFrame = useCallback((frame: ImageData) => {
    latestLiveRef.current = frame;
    setLiveFrame(frame);
    setFrozenFrame(cloneFrame(frame));
    setFrozen(false);
  }, []);

  const applySample = useCallback(async (file: string) => {
    try {
      setStillFrame(picture(await loadImage(`${base}samples/${file}`)));
      setLoadError(undefined);
    } catch (failure) {
      setLoadError(String(failure));
    }
  }, [base, setStillFrame]);

  useEffect(() => {
    void applySample(selectedSample);
  }, [applySample, selectedSample]);

  const onFrame = useCallback((frame: ImageData) => {
    latestLiveRef.current = frame;
    setLiveFrame(frame);
  }, []);
  const video = useVideoSource(onFrame);
  const isStreaming = video.source !== 'image';

  useEffect(() => {
    if (isStreaming !== prevStreaming.current) {
      onBrightnessDefault(isStreaming ? 0 : STILL_DEFAULT_BRIGHTEN);
      prevStreaming.current = isStreaming;
    }
  }, [isStreaming, onBrightnessDefault]);

  const backToImage = () => {
    video.stop();
    onBrightnessDefault(STILL_DEFAULT_BRIGHTEN);
    void applySample(selectedSample);
  };
  const freezeCurrent = () => {
    video.pause();
    if (latestLiveRef.current) setFrozenFrame(cloneFrame(latestLiveRef.current));
    setFrozen(true);
  };
  const useCurrent = () => {
    if (latestLiveRef.current) setFrozenFrame(cloneFrame(latestLiveRef.current));
  };
  const uploadImage = async (file?: File) => {
    if (!file) return;
    const url = URL.createObjectURL(file);
    try {
      video.stop();
      onBrightnessDefault(STILL_DEFAULT_BRIGHTEN);
      setStillFrame(picture(await loadImage(url)));
    } finally {
      URL.revokeObjectURL(url);
    }
  };
  const resumeLive = () => {
    setFrozen(false);
    video.resume();
  };

  return {
    selectedSample, setSelectedSample, liveFrame, frozenFrame, frozen, loadError,
    video, isStreaming, backToImage, freezeCurrent, useCurrent, uploadImage, resumeLive,
  };
}

function dispatchMatchCycle(
  deps: MatchDeps,
  generation: number,
  keyChanged: boolean,
  drawState: DrawState,
  worker: TemplateWorkerClient | null,
): RunState {
  const {wasm, liveFrame, frozenFrame, template, region, isStreaming, method, brighten, masked, useOxi, useIp, oxiFn, ipFn} = deps;
  const frameBytes = new Uint8Array(liveFrame!.data.buffer);
  const relitBlur = isStreaming ? 0 : 1;
  const baseArgs = [frameBytes, liveFrame!.width, liveFrame!.height, template!.bytes, template!.width, template!.height, method, brighten, relitBlur];
  const oxiOut = runOxipixPass(wasm!, oxiFn, baseArgs, useOxi, masked);
  drawState.liveFrame = liveFrame;
  drawState.frozenFrame = frozenFrame;
  drawState.region = region;
  drawState.cut = isStreaming ? undefined : region;
  drawState.oxiRun = oxiOut.run;
  drawState.oxiSearch = oxiOut.search;
  drawState.oxiHeatmap = oxiOut.heatmap;
  nextIpState(drawState, useIp, useIp && isStreaming && !keyChanged);
  if (useIp) {
    const needAux = oxiOut.run.match ? 0 : 1;
    worker?.submit({
      generation, fnName: ipFn, frame: frameBytes, fw: liveFrame!.width, fh: liveFrame!.height,
      tmpl: template!.bytes, tw: template!.width, th: template!.height, method, brighten, relitBlur, masked,
      withHeatmap: needAux, withPreview: needAux,
    });
  }
  return {oxi: drawState.oxiRun, ip: drawState.ipRun};
}

function useNonBlockingDualMatch(
  matchCanvas: React.RefObject<HTMLCanvasElement | null>,
  mapCanvas: React.RefObject<HTMLCanvasElement | null>,
  deps: MatchDeps,
) {
  const [runs, setRuns] = useState<RunState>({ip: {}, oxi: {}});
  const workerRef = useRef<TemplateWorkerClient | null>(null);
  const genRef = useRef(0);
  const drawRef = useRef<DrawState>({oxiRun: {}, ipRun: {}});
  const prevKeyRef = useRef('');
  const {base, version, wasm, liveFrame, frozenFrame, template, region, isStreaming, method, masked, useOxi, useIp, brighten} = deps;

  useEffect(() => {
    const client = new TemplateWorkerClient(
      buildWorkerUrl(base, 'workers/template-match.js', version),
      buildWorkerUrl(base, 'wasm/cvg_live.js', version),
      buildWorkerUrl(base, 'wasm/cvg_live_bg.wasm', version),
      (reply) => {
        if (reply.generation !== -1 && reply.generation !== genRef.current) return;
        applyWorkerReplyToState(reply, drawRef.current);
        redrawCanvases(matchCanvas.current, mapCanvas.current, drawRef.current);
        setRuns({oxi: drawRef.current.oxiRun, ip: drawRef.current.ipRun});
      },
    );
    workerRef.current = client;
    return () => {
      client.dispose();
      workerRef.current = null;
    };
  }, [base, version, matchCanvas, mapCanvas]);

  const configKey = useMemo(
    () => `${isStreaming}|${method}|${masked}|${useOxi}|${useIp}|${region?.x}|${region?.y}|${region?.width}|${region?.height}|${isStreaming ? 0 : brighten}`,
    [isStreaming, method, masked, useOxi, useIp, region, brighten],
  );

  useEffect(() => {
    if (!wasm || !liveFrame || !frozenFrame || !template || !region) return;
    const keyChanged = configKey !== prevKeyRef.current;
    if (keyChanged) {
      genRef.current += 1;
      prevKeyRef.current = configKey;
      workerRef.current?.cancelPending();
    }
    // Paint oxipix immediately on the main thread without waiting for imageproc.
    const next = dispatchMatchCycle(deps, genRef.current, keyChanged, drawRef.current, workerRef.current);
    redrawCanvases(matchCanvas.current, mapCanvas.current, drawRef.current);
    setRuns(next);
  }, [matchCanvas, mapCanvas, configKey, wasm, liveFrame, frozenFrame, template, region, method, brighten, masked, useOxi, useIp, isStreaming]);

  return runs;
}

function SelectControl({label, options, value, onChange, disabled}: {
  label: string; options: {value: string | number; label: string}[];
  value: string | number; onChange: (next: string) => void; disabled?: boolean;
}) {
  return (
    <label className={styles.control}>
      <span>{label}</span>
      <select value={value} disabled={disabled} onChange={(e) => onChange(e.target.value)}>
        {options.map((opt) => (
          <option key={opt.value} value={opt.value}>{opt.label}</option>
        ))}
      </select>
    </label>
  );
}

function ControlsBar({samples, sample, selectedSample, onSample, method, onMethod, brighten, onBrighten, masked, onMasked, isStreaming}: {
  samples?: SampleChoice[]; sample: string; selectedSample: string; onSample: (s: string) => void;
  method: number; onMethod: (n: number) => void; brighten: number; onBrighten: (n: number) => void;
  masked: number; onMasked: (n: number) => void; isStreaming: boolean;
}) {
  const sampleOpts = useMemo(
    () => (samples ?? [{file: sample, label: sample}]).map((s) => ({value: s.file, label: s.label})),
    [samples, sample],
  );
  return (
    <div className={styles.controls}>
      {samples && (
        <SelectControl label="Sample image" options={sampleOpts} value={selectedSample} disabled={isStreaming} onChange={onSample} />
      )}
      <SelectControl label="Method" options={METHOD_OPTIONS.map((label, value) => ({value, label}))} value={method} onChange={(v) => onMethod(Number(v))} />
      <label className={styles.control}>
        <span>Brightness shift: {brighten}</span>
        <input type="range" min={0} max={100} step={5} value={brighten} onChange={(e) => onBrighten(Number(e.target.value))} />
      </label>
      <SelectControl label="Mask" options={MASK_OPTIONS.map((label, value) => ({value, label}))} value={masked} onChange={(v) => onMasked(Number(v))} />
    </div>
  );
}

function BackendBar({oxiLabel, useOxi, useIp, masked, onToggleOxi, onToggleIp}: {
  oxiLabel: string; useOxi: boolean; useIp: boolean; masked: number;
  onToggleOxi: () => void; onToggleIp: () => void;
}) {
  return (
    <div className={styles.backendBar}>
      <label>
        <input type="checkbox" checked={useOxi} disabled={useOxi && !useIp} onChange={onToggleOxi} />
        <span className={styles.swatchOxi} aria-hidden="true" />
        <span>{oxiLabel}</span>
        {masked !== 0 && <span className={styles.timing}>(unmasked only)</span>}
      </label>
      <label>
        <input type="checkbox" checked={useIp} disabled={useIp && !useOxi} onChange={onToggleIp} />
        <span className={styles.swatchIp} aria-hidden="true" />
        <span>image + imageproc</span>
      </label>
    </div>
  );
}

function TrackActionBar({visible, showResume, frozen, onFreeze, onResume, onUseCurrent}: {
  visible: boolean; showResume: boolean; frozen: boolean;
  onFreeze: () => void; onResume: () => void; onUseCurrent: () => void;
}) {
  if (!visible) return null;
  return (
    <div className={styles.trackActions}>
      <button type="button" className={styles.trackPrimary} onClick={showResume ? onResume : onFreeze}>
        {showResume ? 'Resume live tracking' : 'Freeze frame to select template'}
      </button>
      <button type="button" onClick={onUseCurrent}>Use current frame as template</button>
      {frozen && <span className={styles.trackStatus}>Frame frozen — drag a box on the template panel</span>}
    </div>
  );
}

function TrackPanels({templateCanvas, matchCanvas, mapCanvas, frozenFrame, region, onRegion, onReset, onPointerDown, isStreaming, loadError}: {
  templateCanvas: React.RefObject<HTMLCanvasElement | null>;
  matchCanvas: React.RefObject<HTMLCanvasElement | null>;
  mapCanvas: React.RefObject<HTMLCanvasElement | null>;
  frozenFrame?: ImageData; region?: Region; onRegion: (r: Region) => void; onReset: () => void;
  onPointerDown: () => void; isStreaming: boolean; loadError?: string;
}) {
  const inputCanvas = <canvas ref={templateCanvas} />;
  return (
    <div className={styles.pictures}>
      <figure onPointerDownCapture={onPointerDown}>
        {frozenFrame && region ? (
          <RegionOverlay size={frozenFrame} region={region} onChange={onRegion} onReset={onReset}>{inputCanvas}</RegionOverlay>
        ) : inputCanvas}
        <figcaption>{isStreaming ? 'Template frame (drag to select)' : 'Input (drag to select template)'}</figcaption>
      </figure>
      <figure>
        <canvas ref={matchCanvas} />
        <figcaption>
          {isStreaming ? 'Live match' : 'Relit copy'} (
          {!isStreaming && <><span className={styles.swatchCut} aria-hidden="true" />cut, </>}
          <span className={styles.swatchIp} aria-hidden="true" />imageproc,{' '}
          <span className={styles.swatchOxi} aria-hidden="true" />oxipix)
          {loadError && <span className={styles.failure}>{loadError}</span>}
        </figcaption>
      </figure>
      <figure>
        <canvas ref={mapCanvas} />
        <figcaption>Match score map (bright = best · cyan + imageproc, red × oxipix)</figcaption>
      </figure>
    </div>
  );
}

function ReadoutCard({title, swatchClass, run, cut, isStreaming}: {
  title: string; swatchClass: string; run: BackendRun; cut: Region | undefined; isStreaming: boolean;
}) {
  const timing = formatTiming(run);
  return (
    <div className={styles.readoutCard}>
      <div className={styles.readoutHeader}>
        <span className={swatchClass} aria-hidden="true" />
        <strong>{title}</strong>
        {timing && <span className={styles.timing}> {timing}</span>}
      </div>
      <div className={styles.readoutValue}>{formatRun(run, cut, isStreaming)}</div>
    </div>
  );
}

function TrackFooter({status, onUpload, onReset}: {status: string; onUpload: (f?: File) => void; onReset: () => void}) {
  return (
    <div className={styles.footer}>
      <label className={styles.upload}>
        Use your own image
        <input type="file" accept="image/*" onChange={(e) => onUpload(e.target.files?.[0])} />
      </label>
      <button type="button" onClick={onReset}>Back to the sample</button>
      <span className={styles.status}>{status}. Your video and camera never leave this page.</span>
    </div>
  );
}

function toggleGuard(current: boolean, other: boolean, setter: React.Dispatch<React.SetStateAction<boolean>>) {
  if (!current || other) setter(!current);
}

function Tracker({fn, alt, sample, samples}: Props) {
  const base = useBaseUrl('/');
  const version = String(useDocusaurusContext().siteConfig.customFields?.buildTime ?? '');
  const {wasm, status} = useTrackerWasm(base, version);
  const [method, setMethod] = useState(3);
  const [brighten, setBrighten] = useState(STILL_DEFAULT_BRIGHTEN);
  const [masked, setMasked] = useState(0);
  const [useOxi, setUseOxi] = useState(true);
  const [useIp, setUseIp] = useState(true);

  const media = useMediaState(base, sample, setBrighten);
  const templateCanvas = useRef<HTMLCanvasElement>(null);
  const matchCanvas = useRef<HTMLCanvasElement>(null);
  const mapCanvas = useRef<HTMLCanvasElement>(null);
  const {region, setRegion, reset: resetRegion} = useRegion(media.frozenFrame, TEMPLATE_SPEC);

  useEffect(() => {
    if (media.frozenFrame) show(templateCanvas.current, media.frozenFrame);
  }, [media.frozenFrame]);

  const template = useMemo(() => cropTemplate(media.frozenFrame, region), [media.frozenFrame, region]);
  const runs = useNonBlockingDualMatch(matchCanvas, mapCanvas, {
    base, version, wasm, ipFn: fn, oxiFn: alt.fn, liveFrame: media.liveFrame, frozenFrame: media.frozenFrame,
    template, region, method, brighten, masked, useOxi, useIp, isStreaming: media.isStreaming,
  });

  const oxiLabel = alt.label ? `${alt.label} (FFT)` : 'oxipix (FFT)';
  const showResume = media.isStreaming && (media.frozen || !media.video.playing);
  const onPointerDown = () => media.isStreaming && media.video.playing && media.freezeCurrent();

  return (
    <div className={styles.live}>
      <ControlsBar
        samples={samples} sample={sample} selectedSample={media.selectedSample} onSample={media.setSelectedSample}
        method={method} onMethod={setMethod} brighten={brighten} onBrighten={setBrighten}
        masked={masked} onMasked={setMasked} isStreaming={media.isStreaming}
      />
      <BackendBar
        oxiLabel={oxiLabel} useOxi={useOxi} useIp={useIp} masked={masked}
        onToggleOxi={() => toggleGuard(useOxi, useIp, setUseOxi)}
        onToggleIp={() => toggleGuard(useIp, useOxi, setUseIp)}
      />
      <SourceBar video={media.video} onImage={media.backToImage} />
      <TrackActionBar
        visible={media.isStreaming} showResume={showResume} frozen={media.frozen}
        onFreeze={media.freezeCurrent} onResume={media.resumeLive} onUseCurrent={media.useCurrent}
      />
      <TrackPanels
        templateCanvas={templateCanvas} matchCanvas={matchCanvas} mapCanvas={mapCanvas}
        frozenFrame={media.frozenFrame} region={region} onRegion={setRegion} onReset={resetRegion}
        onPointerDown={onPointerDown} isStreaming={media.isStreaming} loadError={media.loadError}
      />
      <div className={styles.readoutGrid}>
        <ReadoutCard title={oxiLabel} swatchClass={styles.swatchOxi} run={runs.oxi} cut={region} isStreaming={media.isStreaming} />
        <ReadoutCard title="image + imageproc" swatchClass={styles.swatchIp} run={runs.ip} cut={region} isStreaming={media.isStreaming} />
      </div>
      <TrackFooter status={status} onUpload={(f) => void media.uploadImage(f)} onReset={media.backToImage} />
    </div>
  );
}

export default function TemplateTrackExample(props: Props): React.ReactElement {
  return <BrowserOnly fallback={<p>Loading the live example…</p>}>{() => <Tracker {...props} />}</BrowserOnly>;
}
