import { useEffect, useRef, useState } from "react";
import { ogImage, type Article } from "../../lib/api";

const resolved = new Map<string, string | null>();

/** Lazily fetch the article page's og:image once a card is visible. */
export function useOgImage(article: Article) {
  const [imageUrl, setImageUrl] = useState<string | null>(
    article.imageUrl ?? resolved.get(article.link) ?? null,
  );
  const cardRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    setImageUrl(article.imageUrl ?? resolved.get(article.link) ?? null);
  }, [article.id, article.imageUrl, article.link]);

  useEffect(() => {
    if (article.imageUrl !== null || resolved.has(article.link)) {
      return;
    }

    const node = cardRef.current;
    if (node === null || typeof IntersectionObserver === "undefined") {
      return;
    }

    let cancelled = false;
    const observer = new IntersectionObserver((entries) => {
      if (!entries.some((entry) => entry.isIntersecting)) {
        return;
      }
      observer.disconnect();
      ogImage(article.id, article.link)
        .then((found) => {
          resolved.set(article.link, found);
          if (!cancelled) {
            setImageUrl(found);
          }
        })
        .catch(() => resolved.set(article.link, null));
    });

    observer.observe(node);
    return () => {
      cancelled = true;
      observer.disconnect();
    };
  }, [article.id, article.imageUrl, article.link]);

  return { imageUrl, cardRef };
}
