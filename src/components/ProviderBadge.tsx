import type { FeedProvider } from "../lib/api";

const LABELS: Record<Exclude<FeedProvider, "direct">, string> = {
  google: "Google News",
  bing: "Bing News",
};

interface Props {
  provider: FeedProvider;
  compact?: boolean;
}

/** Marks sources whose articles arrive through a search index, not the site. */
export default function ProviderBadge({ provider, compact = false }: Props) {
  if (provider === "direct") {
    return null;
  }

  const index = LABELS[provider];
  const description = `Articles come via ${index}, not the site's own feed`;

  return (
    <span
      className={`provider-badge${compact ? " provider-badge--compact" : ""}`}
      title={description}
      aria-label={description}
    >
      <svg viewBox="0 0 16 16" aria-hidden="true" focusable="false">
        <path d="M6.2 9.8 9.8 6.2M6.6 4.4 8 3a2.6 2.6 0 0 1 3.7 3.7l-1.4 1.4M9.4 11.6 8 13a2.6 2.6 0 0 1-3.7-3.7l1.4-1.4" />
      </svg>
      {!compact && <span>via {index}</span>}
    </span>
  );
}
