import { useEffect, useRef, useState, type MouseEvent } from "react";
import type { Article } from "../../lib/api";
import ProviderBadge from "../../components/ProviderBadge";
import { relativeTime } from "../../lib/format";
import ShareMenu from "../share/ShareMenu";
import { useOgImage } from "./useOgImage";

export type CardVariant = "hero" | "wide" | "normal";

interface Props {
  article: Article;
  variant?: CardVariant;
  index?: number;
  focused?: boolean;
  onOpen: (article: Article) => void;
  onToggleStar: (article: Article) => void;
  onToggleRead: (article: Article) => void;
}

function initials(value: string): string {
  return value
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part[0]?.toUpperCase() ?? "")
    .join("");
}

export default function ArticleCard({
  article,
  variant = "normal",
  index = 0,
  focused = false,
  onOpen,
  onToggleStar,
  onToggleRead,
}: Props) {
  const { imageUrl, cardRef } = useOgImage(article);
  const [shareOpen, setShareOpen] = useState(false);
  const [copied, setCopied] = useState(false);
  const copyTimer = useRef<number | null>(null);
  const TitleTag = variant === "hero" ? "h2" : "h3";

  useEffect(
    () => () => {
      if (copyTimer.current !== null) {
        window.clearTimeout(copyTimer.current);
      }
    },
    [],
  );

  const copyLink = async (event: MouseEvent<HTMLButtonElement>) => {
    event.stopPropagation();
    try {
      await navigator.clipboard.writeText(article.link);
      setCopied(true);
      if (copyTimer.current !== null) {
        window.clearTimeout(copyTimer.current);
      }
      copyTimer.current = window.setTimeout(() => setCopied(false), 1800);
    } catch {
      setCopied(false);
    }
  };

  return (
    <article
      ref={cardRef}
      className={`card card--${variant}${shareOpen ? " is-share-open" : ""}${focused ? " is-focused" : ""}${article.read ? " is-read" : ""}`}
      style={{ animationDelay: `${Math.min(index, 12) * 20}ms` }}
      tabIndex={0}
      data-article-id={article.id}
      aria-label={article.title}
      onClick={() => onOpen(article)}
      onKeyDown={(event) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          onOpen(article);
        }
      }}
    >
      {imageUrl !== null ? (
        <img className="card__image" src={imageUrl} alt="" loading="lazy" />
      ) : (
        <div className="card__image card__image--empty" aria-hidden="true">
          <span>{initials(article.sourceTitle)}</span>
        </div>
      )}

      <div className="card__body">
        <p className="card__meta">
          <span>{article.sourceTitle}</span>
          <ProviderBadge provider={article.sourceProvider} compact />
          {article.publishedAt !== null && (
            <>
              <span aria-hidden="true">·</span>
              <time dateTime={new Date(article.publishedAt).toISOString()}>
                {relativeTime(article.publishedAt)}
              </time>
            </>
          )}
        </p>

        <TitleTag className="card__title">{article.title}</TitleTag>
        {article.summary !== "" && <p className="card__summary">{article.summary}</p>}

        <div className="card__actions">
          <button
            type="button"
            className="icon-button"
            aria-label={article.read ? "Mark as unread" : "Mark as read"}
            aria-pressed={article.read}
            title={article.read ? "Mark as unread" : "Mark as read"}
            onClick={(event) => {
              event.stopPropagation();
              onToggleRead(article);
            }}
          >
            {article.read ? "✓" : "○"}
          </button>

          <button
            type="button"
            className={`icon-button ${article.starred ? "is-starred" : ""}`}
            aria-label={article.starred ? "Unstar article" : "Star article"}
            aria-pressed={article.starred}
            onClick={(event) => {
              event.stopPropagation();
              onToggleStar(article);
            }}
          >
            {article.starred ? "★" : "☆"}
          </button>

          <button
            type="button"
            className="icon-button"
            aria-label="Copy link"
            title="Copy link"
            onClick={(event) => void copyLink(event)}
          >
            {copied ? "Copied" : "Copy"}
          </button>

          <button
            type="button"
            className="icon-button"
            aria-label="Share article"
            aria-haspopup="menu"
            aria-expanded={shareOpen}
            onClick={(event) => {
              event.stopPropagation();
              setShareOpen((open) => !open);
            }}
          >
            Share
          </button>

          {shareOpen && (
            <div onClick={(event) => event.stopPropagation()}>
              <ShareMenu article={article} onClose={() => setShareOpen(false)} />
            </div>
          )}
        </div>
      </div>
    </article>
  );
}
