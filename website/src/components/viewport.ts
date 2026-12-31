import {useCallback, useEffect, useRef, useState, type RefObject} from 'react';

type ViewportState = {
  /** True while the element is near the viewport and the document tab is visible. */
  inView: boolean;
  /** Latches true once the element has entered (or come near) the viewport. */
  hasEntered: boolean;
};

/** Tracks viewport visibility so heavy live examples stay idle offscreen or in background tabs. */
export function useInView(ref: RefObject<Element | null>, rootMargin = '200px'): ViewportState {
  const [intersecting, setIntersecting] = useState(false);
  const [hasEntered, setHasEntered] = useState(false);
  const [tabVisible, setTabVisible] = useState(() => (typeof document === 'undefined' ? true : !document.hidden));

  useEffect(() => {
    const onVisibility = () => setTabVisible(!document.hidden);
    document.addEventListener('visibilitychange', onVisibility);
    return () => document.removeEventListener('visibilitychange', onVisibility);
  }, []);

  useEffect(() => {
    const node = ref.current;
    if (!node) return;
    if (typeof IntersectionObserver === 'undefined') {
      setIntersecting(true);
      setHasEntered(true);
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        const visible = entries.some((entry) => entry.isIntersecting);
        setIntersecting(visible);
        if (visible) setHasEntered(true);
      },
      {rootMargin},
    );
    observer.observe(node);
    return () => observer.disconnect();
  }, [ref, rootMargin]);

  return {inView: intersecting && tabVisible, hasEntered};
}

/** Tracks concurrent worker calls for one component so video capture skips frames while busy. */
export function useBusyTracker() {
  const pendingRef = useRef(0);
  const busyRef = useRef(false);
  const trackBusy = useCallback((delta: number) => {
    pendingRef.current = Math.max(0, pendingRef.current + delta);
    busyRef.current = pendingRef.current > 0;
  }, []);
  return {busyRef, trackBusy};
}
