import React, {useCallback, useEffect, useRef, useState} from 'react';
import {pixelsOf} from './pixels';
import styles from './LiveExample.module.css';

/** What the live view is fed from; the still picture is the default. */
type Source = 'image' | 'video' | 'camera';

/** Points the element at its input and returns how to let go of it. */
type Attach = (element: HTMLVideoElement) => Promise<() => void>;

const fromFile =
  (file: File): Attach =>
  async (element) => {
    const url = URL.createObjectURL(file);
    element.src = url;
    element.loop = true;
    return () => URL.revokeObjectURL(url);
  };

const fromCamera: Attach = async (element) => {
  const stream = await navigator.mediaDevices.getUserMedia({video: true, audio: false});
  element.srcObject = stream;
  return () => stream.getTracks().forEach((track) => track.stop());
};

type VideoOptions = {
  /** Stops pulling frames while offscreen or while the browser tab is hidden. */
  active?: boolean;
  /** Skips canvas readback while a previous frame is still running in the worker. */
  busyRef?: React.RefObject<boolean>;
};

/** Hands each new frame of the playing element to `onFrame`, at most once per repaint. */
function useFrames(
  element: React.RefObject<HTMLVideoElement | undefined>,
  playing: boolean,
  onFrame: (frame: ImageData) => void,
  options?: VideoOptions,
) {
  const active = options?.active ?? true;
  const busyRef = options?.busyRef;
  useEffect(() => {
    if (!playing || !active) return;
    let handle = 0;
    let shown = -1;
    const tick = () => {
      const video = element.current;
      const ready = video && video.readyState >= video.HAVE_CURRENT_DATA && video.currentTime !== shown;
      if (ready && !busyRef?.current) {
        shown = video.currentTime;
        onFrame(pixelsOf(video, {width: video.videoWidth, height: video.videoHeight}));
      }
      handle = requestAnimationFrame(tick);
    };
    handle = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(handle);
  }, [element, playing, active, busyRef, onFrame]);
}

/** A video file or the camera as the input, released on `stop`, on a new choice and when the page closes. */
export function useVideoSource(onFrame: (frame: ImageData) => void, options?: VideoOptions) {
  const [source, setSource] = useState<Source>('image');
  const [playing, setPlaying] = useState(false);
  const [error, setError] = useState<string>();
  const element = useRef<HTMLVideoElement | undefined>(undefined);
  const release = useRef<(() => void) | undefined>(undefined);
  /** Counts choices, so a camera that is granted after the reader moved on is closed at once. */
  const turn = useRef(0);

  const stop = useCallback(() => {
    turn.current += 1;
    element.current?.pause();
    element.current = undefined;
    release.current?.();
    release.current = undefined;
    setPlaying(false);
    setSource('image');
    setError(undefined);
  }, []);
  useEffect(() => stop, [stop]);

  const start = async (kind: Source, attach: Attach) => {
    stop();
    const mine = turn.current;
    const video = document.createElement('video');
    video.muted = true;
    video.playsInline = true;
    try {
      const letGo = await attach(video);
      if (mine !== turn.current) return letGo();
      release.current = letGo;
      element.current = video;
      setSource(kind);
      await video.play();
      if (mine === turn.current) setPlaying(true);
    } catch (failure) {
      if (mine !== turn.current) return;
      stop();
      setError(`Cannot use the ${kind}: ${failure instanceof Error ? failure.message : String(failure)}`);
    }
  };

  const pause = useCallback(() => {
    element.current?.pause();
    setPlaying(false);
  }, []);

  const resume = useCallback(() => {
    if (!element.current) return;
    void element.current.play();
    setPlaying(true);
  }, []);

  const toggle = () => {
    if (playing) pause();
    else resume();
  };

  useFrames(element, playing, onFrame, options);

  return {
    source,
    playing,
    error,
    stop,
    pause,
    resume,
    toggle,
    playFile: (file?: File) => void (file && start('video', fromFile(file))),
    startCamera: () => void start('camera', fromCamera),
  };
}

/** The buttons that switch between the still picture, a video file and the camera. */
export function SourceBar({video, onImage}: {video: ReturnType<typeof useVideoSource>; onImage: () => void}) {
  return (
    <div className={styles.sources}>
      <span>Input:</span>
      <button type="button" aria-pressed={video.source === 'image'} onClick={onImage}>
        Image
      </button>
      <label className={styles.filePick} data-active={video.source === 'video'}>
        Video file
        <input
          type="file"
          accept="video/*"
          onChange={(e) => {
            video.playFile(e.target.files?.[0]);
            e.target.value = '';
          }}
        />
      </label>
      <button type="button" aria-pressed={video.source === 'camera'} onClick={video.startCamera}>
        Camera
      </button>
      {video.source !== 'image' && (
        <button type="button" onClick={video.toggle}>
          {video.playing ? 'Pause' : 'Resume'}
        </button>
      )}
      {video.error && <span className={styles.failure}>{video.error}</span>}
    </div>
  );
}
