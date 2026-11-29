import { useEffect, useMemo, useRef, useState } from "react";

const STEP = 60;

/** Render magazine cards in chunks so thousands of stored articles stay cheap. */
export function useIncrementalList<T>(items: T[], step = STEP) {
  const [count, setCount] = useState(step);
  const sentinelRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    setCount(step);
  }, [items, step]);

  useEffect(() => {
    const node = sentinelRef.current;
    if (node === null || count >= items.length || typeof IntersectionObserver === "undefined") {
      return;
    }

    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) {
        setCount((current) => Math.min(current + step, items.length));
      }
    });

    observer.observe(node);
    return () => observer.disconnect();
  }, [count, items.length, step]);

  const visible = useMemo(() => items.slice(0, count), [items, count]);

  return { visible, sentinelRef, hasMore: count < items.length };
}
