import { useEffect, useMemo, type MouseEvent } from "react";
import DOMPurify from "dompurify";
import ProviderBadge from "../../components/ProviderBadge";
import type { Article } from "../../lib/api";
import { relativeTime } from "../../lib/format";

interface Props {
  article: Article;
  loading: boolean;
  onClose: () => void;
  onOpenOriginal: (url: string) => void;
}

export default function ReaderPanel({ article, loading, onClose, onOpenOriginal }: Props) {
  const clean = useMemo(
    () => DOMPurify.sanitize(article.content ?? "", { USE_PROFILES: { html: true } }),
    [article.id, article.content],
  );

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        onClose();
      }
    };
    document.addEventListener("keydown", onKeyDown);
    document.body.classList.add("reader-open");
    return () => {
      document.removeEventListener("keydown", onKeyDown);
      document.body.classList.remove("reader-open");
    };
  }, [onClose]);

  const handleContentClick = (event: MouseEvent<HTMLDivElement>) => {
    const anchor = (event.target as HTMLElement).closest("a");
    if (anchor === null) {
      return;
    }
    const href = anchor.getAttribute("href");
    if (href !== null) {
      event.preventDefault();
      onOpenOriginal(href);
    }
  };

  return (
    <div
      className="reader-overlay"
      role="presentation"
      onClick={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <aside className="reader" role="dialog" aria-modal="true" aria-labelledby="reader-title">
        <header className="reader__header">
          <p className="reader__meta">
            <span>{article.sourceTitle}</span>
            <ProviderBadge provider={article.sourceProvider} compact />
            {article.publishedAt !== null && (
              <>
                <span aria-hidden="true">·</span>
                <span>{relativeTime(article.publishedAt)}</span>
              </>
            )}
          </p>
          <button type="button" className="icon-button" onClick={onClose} aria-label="Close reader">
            ×
          </button>
        </header>

        <div className="reader__scroll">
          <h2 id="reader-title" className="reader__title">
            {article.title}
          </h2>

          {article.imageUrl !== null && (
            <img className="reader__image" src={article.imageUrl} alt="" loading="lazy" />
          )}

          <button
            type="button"
            className="button button--primary reader__original"
            onClick={() => onOpenOriginal(article.link)}
          >
            Open original
          </button>

          {loading ? (
            <div className="reader__loading">
              <span className="spinner" aria-hidden="true" />
              <p>Loading article…</p>
            </div>
          ) : clean !== "" ? (
            <div
              className="reader__content"
              onClick={handleContentClick}
              dangerouslySetInnerHTML={{ __html: clean }}
            />
          ) : (
            <p className="reader__content">{article.summary}</p>
          )}
        </div>
      </aside>
    </div>
  );
}
