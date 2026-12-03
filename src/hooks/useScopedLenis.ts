import { useEffect, useRef } from "react";
import Lenis from "lenis";

interface UseScopedLenisOptions {
  enabled: boolean;
}

/**
 * Attaches a darkroomengineering/lenis smooth scroll instance to a fixed-viewport
 * scroll container, stopping automatically when collapsed to overlay or hidden.
 */
export function useScopedLenis({ enabled }: UseScopedLenisOptions) {
  const wrapperRef = useRef<HTMLDivElement | null>(null);
  const contentRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const wrapper = wrapperRef.current;
    const content = contentRef.current;
    if (!enabled || !wrapper || !content) {
      return;
    }

    const lenis = new Lenis({
      wrapper,
      content,
      autoRaf: true,
      lerp: 0.14,
      wheelMultiplier: 0.9,
      respectReducedMotion: true,
    });

    const onVisibilityChange = () => {
      if (document.hidden) {
        lenis.stop();
      } else {
        lenis.start();
      }
    };

    document.addEventListener("visibilitychange", onVisibilityChange);

    return () => {
      document.removeEventListener("visibilitychange", onVisibilityChange);
      lenis.destroy();
    };
  }, [enabled]);

  return { wrapperRef, contentRef };
}
