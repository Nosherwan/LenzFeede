import { useCallback, useEffect, useRef, useState } from "react";
import {
  getArticle,
  getArticles,
  getSources,
  markRead,
  refresh,
  removeSource,
  renameSource,
  setStarred,
  toAppError,
  type Article,
  type ArticleFilter,
  type Source,
  type SourceError,
} from "./lib/api";
import { openExternal } from "./lib/open";
import ProviderBadge from "./components/ProviderBadge";
import MagazineGrid from "./features/articles/MagazineGrid";
import ReaderPanel from "./features/reader/ReaderPanel";
import AddSourcePanel from "./features/sources/AddSourcePanel";
import SourceSidebar from "./features/sources/SourceSidebar";

const FILTER_LABELS: Record<ArticleFilter, string> = {
  all: "All articles",
  unread: "Unread",
  starred: "Starred",
};

export default function App() {
  const [sources, setSources] = useState<Source[]>([]);
  const [selectedSourceId, setSelectedSourceId] = useState<number | null>(null);
  const [filter, setFilter] = useState<ArticleFilter>("all");
  const [articles, setArticles] = useState<Article[]>([]);
  const [articlesLoading, setArticlesLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [refreshErrors, setRefreshErrors] = useState<SourceError[]>([]);
  const [banner, setBanner] = useState<string | null>(null);
  const [addOpen, setAddOpen] = useState(false);
  const [reader, setReader] = useState<Article | null>(null);
  const [readerLoading, setReaderLoading] = useState(false);
  const bootstrapped = useRef(false);

  const loadSources = useCallback(async () => {
    try {
      setSources(await getSources());
    } catch (error) {
      setBanner(toAppError(error).message);
    }
  }, []);

  const loadArticles = useCallback(
    async (query?: { sourceId: number | null; filter: ArticleFilter }) => {
      const target = query ?? { sourceId: selectedSourceId, filter };
      setArticlesLoading(true);
      try {
        setArticles(await getArticles(target));
      } catch (error) {
        setBanner(toAppError(error).message);
      } finally {
        setArticlesLoading(false);
      }
    },
    [selectedSourceId, filter],
  );

  const runRefresh = useCallback(async () => {
    setRefreshing(true);
    try {
      const report = await refresh();
      setRefreshErrors(report.errors);
    } catch (error) {
      setBanner(toAppError(error).message);
    } finally {
      setRefreshing(false);
    }
  }, []);

  useEffect(() => {
    void loadArticles();
  }, [loadArticles]);

  useEffect(() => {
    if (bootstrapped.current) {
      return;
    }
    bootstrapped.current = true;

    void (async () => {
      await loadSources();
      await runRefresh();
      await loadSources();
      await loadArticles();
    })();
  }, [loadSources, loadArticles, runRefresh]);

  const handleRefresh = async () => {
    await runRefresh();
    await loadSources();
    await loadArticles();
  };

  const handleRemove = async (id: number) => {
    try {
      await removeSource(id);
      if (selectedSourceId === id) {
        setSelectedSourceId(null);
        await loadArticles({ sourceId: null, filter });
      }
      await loadSources();
    } catch (error) {
      setBanner(toAppError(error).message);
    }
  };

  const handleRename = async (id: number, title: string) => {
    try {
      await renameSource(id, title);
      await loadSources();
    } catch (error) {
      setBanner(toAppError(error).message);
    }
  };

  const handleAdded = async (source: Source) => {
    setSelectedSourceId(source.id);
    setFilter("all");
    await loadSources();
    await loadArticles({ sourceId: source.id, filter: "all" });
  };

  const openArticle = async (article: Article) => {
    setReader(article);
    setReaderLoading(true);

    if (!article.read) {
      setArticles((current) =>
        filter === "unread"
          ? current.filter((item) => item.id !== article.id)
          : current.map((item) => (item.id === article.id ? { ...item, read: true } : item)),
      );
      setSources((current) =>
        current.map((source) =>
          source.id === article.sourceId && source.unreadCount > 0
            ? { ...source, unreadCount: source.unreadCount - 1 }
            : source,
        ),
      );
      markRead(article.id).catch(() => {});
    }

    try {
      setReader(await getArticle(article.id));
    } catch {
      // Keep showing what the list already had.
    } finally {
      setReaderLoading(false);
    }
  };

  const toggleStar = async (article: Article) => {
    const starred = !article.starred;

    setArticles((current) => {
      const next = current.map((item) => (item.id === article.id ? { ...item, starred } : item));
      return filter === "starred" && !starred
        ? next.filter((item) => item.id !== article.id)
        : next;
    });
    setReader((current) =>
      current !== null && current.id === article.id ? { ...current, starred } : current,
    );

    try {
      await setStarred(article.id, starred);
    } catch (error) {
      setBanner(toAppError(error).message);
      await loadArticles();
    }
  };

  const selectedSource = sources.find((source) => source.id === selectedSourceId) ?? null;

  return (
    <div className="app">
      <SourceSidebar
        sources={sources}
        selectedId={selectedSourceId}
        filter={filter}
        refreshing={refreshing}
        onSelectSource={setSelectedSourceId}
        onSelectFilter={setFilter}
        onAdd={() => setAddOpen(true)}
        onRefresh={() => void handleRefresh()}
        onRemove={(id) => void handleRemove(id)}
        onRename={(id, title) => void handleRename(id, title)}
      />

      <main className="main">
        <header className="topbar">
          <div>
            <p className="eyebrow">{FILTER_LABELS[filter]}</p>
            <div className="topbar__heading">
              <h1>{selectedSource?.title ?? "All sources"}</h1>
              {selectedSource !== null && <ProviderBadge provider={selectedSource.provider} />}
            </div>
          </div>
          <p className="topbar__count">
            {articlesLoading
              ? "Loading…"
              : `${articles.length} ${articles.length === 1 ? "article" : "articles"}`}
          </p>
        </header>

        <div className="content">
          {refreshErrors.length > 0 && (
            <div className="banner banner--error" role="status">
              <div>
                <p>Some sources could not be refreshed:</p>
                <ul>
                  {refreshErrors.map((error) => (
                    <li key={`${error.sourceId}-${error.message}`}>
                      <strong>{error.sourceTitle}:</strong> {error.message}
                    </li>
                  ))}
                </ul>
              </div>
              <button type="button" className="button" onClick={() => setRefreshErrors([])}>
                Dismiss
              </button>
            </div>
          )}

          {banner !== null && (
            <div className="banner banner--error" role="alert">
              <p>{banner}</p>
              <button type="button" className="button" onClick={() => setBanner(null)}>
                Dismiss
              </button>
            </div>
          )}

          <MagazineGrid
            articles={articles}
            loading={articlesLoading}
            onOpen={(article) => void openArticle(article)}
            onToggleStar={(article) => void toggleStar(article)}
          />
        </div>
      </main>

      {addOpen && (
        <AddSourcePanel
          onClose={() => setAddOpen(false)}
          onAdded={(source) => void handleAdded(source)}
        />
      )}

      {reader !== null && (
        <ReaderPanel
          article={reader}
          loading={readerLoading}
          onClose={() => setReader(null)}
          onOpenOriginal={(url) => void openExternal(url)}
        />
      )}
    </div>
  );
}
