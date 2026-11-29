import type { Article } from "../../lib/api";
import ArticleCard from "./ArticleCard";
import { useIncrementalList } from "./useIncrementalList";

interface Props {
  articles: Article[];
  loading: boolean;
  focusedId?: number | null;
  onOpen: (article: Article) => void;
  onToggleStar: (article: Article) => void;
  onToggleRead: (article: Article) => void;
}

function SkeletonCard({ hero = false }: { hero?: boolean }) {
  return (
    <div className={`skeleton-card ${hero ? "skeleton-card--hero" : ""}`} aria-hidden="true">
      <div className="skeleton-card__image" />
      <div className="skeleton-card__lines">
        <div className="skeleton-card__line skeleton-card__line--short" />
        <div className="skeleton-card__line" />
        <div className="skeleton-card__line skeleton-card__line--medium" />
      </div>
    </div>
  );
}

export default function MagazineGrid({
  articles,
  loading,
  focusedId = null,
  onOpen,
  onToggleStar,
  onToggleRead,
}: Props) {
  const { visible, sentinelRef, hasMore } = useIncrementalList(articles);

  if (loading && articles.length === 0) {
    return (
      <section className="magazine" aria-busy="true" aria-label="Loading articles">
        <SkeletonCard hero />
        <div className="magazine__grid">
          {Array.from({ length: 6 }, (_, index) => (
            <SkeletonCard key={index} />
          ))}
        </div>
      </section>
    );
  }

  if (articles.length === 0) {
    return (
      <section className="magazine">
        <div className="empty-state">
          <h2>Nothing here yet</h2>
          <p>Add a source, or switch the filter to All.</p>
        </div>
      </section>
    );
  }

  const [hero, ...rest] = visible;

  return (
    <section className="magazine">
      {hero !== undefined && (
        <ArticleCard
          article={hero}
          variant="hero"
          index={0}
          focused={hero.id === focusedId}
          onOpen={onOpen}
          onToggleStar={onToggleStar}
          onToggleRead={onToggleRead}
        />
      )}

      <div className="magazine__grid">
        {rest.map((article, index) => (
          <ArticleCard
            key={article.id}
            article={article}
            variant={index % 5 === 0 ? "wide" : "normal"}
            index={index + 1}
            focused={article.id === focusedId}
            onOpen={onOpen}
            onToggleStar={onToggleStar}
            onToggleRead={onToggleRead}
          />
        ))}
      </div>

      {hasMore && (
        <div className="load-more" ref={sentinelRef}>
          Loading more…
        </div>
      )}
    </section>
  );
}
