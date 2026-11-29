import { useEffect, useState } from "react";
import type { Source } from "../lib/api";

export function faviconUrl(source: Pick<Source, "siteUrl" | "feedUrl">): string | null {
  try {
    const url = new URL(source.siteUrl ?? source.feedUrl);
    return `${url.origin}/favicon.ico`;
  } catch {
    return null;
  }
}

export function duckduckgoFaviconUrl(
  source: Pick<Source, "siteUrl" | "feedUrl">,
): string | null {
  try {
    const host = new URL(source.siteUrl ?? source.feedUrl).hostname;
    return `https://icons.duckduckgo.com/ip3/${host}.ico`;
  } catch {
    return null;
  }
}

interface Props {
  source: Pick<Source, "title" | "siteUrl" | "feedUrl">;
  iconUrl?: string | null;
  className?: string;
}

export default function SourceIcon({ source, iconUrl = null, className }: Props) {
  const [attempt, setAttempt] = useState(0);
  const candidates = [iconUrl ?? faviconUrl(source), duckduckgoFaviconUrl(source)].filter(
    (url): url is string => url !== null,
  );
  const src = candidates[attempt] ?? null;
  const classes = ["source-icon", className].filter(Boolean).join(" ");

  useEffect(() => {
    setAttempt(0);
  }, [source.feedUrl, iconUrl]);

  if (src === null) {
    return (
      <span className={`${classes} source-icon--letter`} aria-hidden="true">
        {source.title.slice(0, 1).toUpperCase()}
      </span>
    );
  }

  return (
    <img
      className={classes}
      src={src}
      alt=""
      width={16}
      height={16}
      loading="lazy"
      onError={() => setAttempt((current) => current + 1)}
    />
  );
}
