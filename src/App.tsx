import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type CSSProperties,
  type PointerEvent as ReactPointerEvent,
} from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  clearData,
  exportData,
  getArticle,
  getArticles,
  getSources,
  importData,
  markAllRead,
  markRead,
  markSourceRead,
  quitApp,
  refresh,
  removeSource,
  renameSource,
  reorderSources,
  setRead,
  setStarred,
  toAppError,
  type Article,
  type ArticleFilter,
  type Source,
  type SourceError,
} from "./lib/api";
import { openExternal } from "./lib/open";
import { acceptEula, hasAcceptedEula } from "./lib/eula";
import {
  clampSidebarWidth,
  DEFAULT_SIDEBAR_WIDTH,
  getHideRead,
  getRefreshMinutes,
  getSidebarWidth,
  MAX_SIDEBAR_WIDTH,
  MIN_SIDEBAR_WIDTH,
  saveHideRead,
  saveRefreshMinutes,
  saveSidebarWidth,
  type RefreshMinutes,
} from "./lib/preferences";
import ProviderBadge from "./components/ProviderBadge";
import SourceIcon from "./components/SourceIcon";
import MagazineGrid from "./features/articles/MagazineGrid";
import ReaderPanel from "./features/reader/ReaderPanel";
import AddSourcePanel from "./features/sources/AddSourcePanel";
import PopularFeedsPanel from "./features/sources/PopularFeedsPanel";
import SourceSidebar from "./features/sources/SourceSidebar";
import AboutPanel from "./features/about/AboutPanel";
import DeleteDataPanel from "./features/about/DeleteDataPanel";
import LicensePanel from "./features/about/LicensePanel";
import EulaGate from "./features/about/EulaGate";

function countLabel(count: number, singular: string): string {
  return `${count.toLocaleString()} ${count === 1 ? singular : `${singular}s`}`;
}

const FILTER_LABELS: Record<ArticleFilter, string> = {
  all: "All articles",
  unread: "Unread",
  starred: "Starred",
  read: "Read articles",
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
  const [popularOpen, setPopularOpen] = useState(false);
  const [aboutOpen, setAboutOpen] = useState(false);
  const [licenseOpen, setLicenseOpen] = useState(false);
  const [deleteDataOpen, setDeleteDataOpen] = useState(false);
  const [dataBusy, setDataBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [eulaAccepted, setEulaAccepted] = useState(() => hasAcceptedEula());
  const [reader, setReader] = useState<Article | null>(null);
  const [readerLoading, setReaderLoading] = useState(false);
  const [focusedId, setFocusedId] = useState<number | null>(null);
  const [refreshMinutes, setRefreshMinutes] = useState<RefreshMinutes>(() => getRefreshMinutes());
  const [hideRead, setHideRead] = useState(() => getHideRead());
  const [sidebarWidth, setSidebarWidth] = useState(() => getSidebarWidth());
  const [resizingSidebar, setResizingSidebar] = useState(false);
  const resizeOrigin = useRef({ x: 0, width: 0 });
  const sidebarWidthRef = useRef(sidebarWidth);
  const bootstrapped = useRef(false);
  const mainRef = useRef<HTMLElement | null>(null);
  const resetScrollOnNextList = useRef(false);

  const loadSources = useCallback(async () => {
    try {
      setSources(await getSources());
    } catch (error) {
      setBanner(toAppError(error).message);
    }
  }, []);

  const loadArticles = useCallback(
    async (query?: { sourceId: number | null; filter: ArticleFilter }) => {
      const sourceId = query?.sourceId ?? selectedSourceId;
      const requestedFilter = query?.filter ?? filter;
      const effectiveFilter = requestedFilter === "all" && hideRead ? "unread" : requestedFilter;
      setArticlesLoading(true);
      try {
        setArticles(await getArticles({ sourceId, filter: effectiveFilter }));
      } catch (error) {
        setBanner(toAppError(error).message);
      } finally {
        setArticlesLoading(false);
      }
    },
    [hideRead, selectedSourceId, filter],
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
      resetScrollOnNextList.current = true;
      await loadArticles();
    })();
  }, [loadSources, loadArticles, runRefresh]);

  const handleRefresh = useCallback(
    async ({ scrollToTop = true }: { scrollToTop?: boolean } = {}) => {
      if (refreshing) {
        return;
      }
      if (scrollToTop) {
        resetScrollOnNextList.current = true;
      }
      await runRefresh();
      await loadSources();
      await loadArticles();
    },
    [refreshing, runRefresh, loadSources, loadArticles],
  );

  useEffect(() => {
    if (!resetScrollOnNextList.current) {
      return;
    }
    resetScrollOnNextList.current = false;
    mainRef.current?.scrollTo({ top: 0, behavior: "auto" });
  }, [articles]);

  useEffect(() => {
    if (refreshMinutes === 0) {
      return;
    }
    const timer = window.setInterval(
      () => void handleRefresh({ scrollToTop: false }),
      refreshMinutes * 60_000,
    );
    return () => window.clearInterval(timer);
  }, [refreshMinutes, handleRefresh]);

  useEffect(() => {
    if (notice === null) {
      return;
    }
    const timer = window.setTimeout(() => setNotice(null), 8000);
    return () => window.clearTimeout(timer);
  }, [notice]);

  const handleExportData = async () => {
    setDataBusy(true);
    setBanner(null);
    try {
      const path = await save({
        title: "Export LenzFeede data",
        defaultPath: `LenzFeede-backup-${new Date().toISOString().slice(0, 10)}.json`,
        filters: [{ name: "LenzFeede backup", extensions: ["json"] }],
      });
      if (path === null) {
        return;
      }
      const summary = await exportData(path);
      const name = path.split(/[\\/]/).pop() ?? path;
      setNotice(
        `Saved ${name} — ${countLabel(summary.sources, "source")} and ${countLabel(
          summary.articles,
          "article",
        )}.`,
      );
    } catch (error) {
      setBanner(toAppError(error).message);
    } finally {
      setDataBusy(false);
    }
  };

  const handleImportData = async () => {
    setDataBusy(true);
    setBanner(null);
    try {
      const path = await open({
        title: "Import LenzFeede backup",
        multiple: false,
        directory: false,
        filters: [{ name: "LenzFeede backup", extensions: ["json"] }],
      });
      if (typeof path !== "string") {
        return;
      }
      const summary = await importData(path);
      await loadSources();
      setSelectedSourceId(null);
      setFilter("all");
      await loadArticles({ sourceId: null, filter: "all" });
      if (summary.sourcesAdded + summary.articlesAdded === 0) {
        setNotice("Nothing new to import — this backup is already in your library.");
      } else {
        const parts = [
          summary.sourcesAdded > 0
            ? `${countLabel(summary.sourcesAdded, "new source")}`
            : null,
          summary.articlesAdded > 0
            ? `${countLabel(summary.articlesAdded, "new article")}`
            : null,
        ].filter((part): part is string => part !== null);
        const existing = summary.sourcesExisting + summary.articlesExisting;
        setNotice(
          `Imported ${parts.join(" and ")}.${
            existing > 0
              ? ` ${countLabel(existing, "existing item")} left unchanged.`
              : ""
          }`,
        );
      }
    } catch (error) {
      setBanner(toAppError(error).message);
    } finally {
      setDataBusy(false);
    }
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

  const handleMarkSourceRead = async (id: number) => {
    try {
      await markSourceRead(id);
      await loadSources();
      await loadArticles();
    } catch (error) {
      setBanner(toAppError(error).message);
    }
  };

  const handleMarkAllRead = async () => {
    try {
      await markAllRead();
      await loadSources();
      await loadArticles();
    } catch (error) {
      setBanner(toAppError(error).message);
    }
  };

  const handleDeleteAllData = async () => {
    await clearData();
    window.localStorage.clear();
    window.sessionStorage.clear();
    setSources([]);
    setArticles([]);
    setSelectedSourceId(null);
    setFilter("all");
    setReader(null);
    setRefreshErrors([]);
    setBanner(null);
    // Reboot the webview so theme/accent reset to their stored defaults.
    window.location.reload();
  };

  const handleAdded = async (source: Source) => {
    setSelectedSourceId(source.id);
    setFilter("all");
    await loadSources();
    await loadArticles({ sourceId: source.id, filter: "all" });
  };

  const updateReadState = useCallback(
    (article: Article, read: boolean) => {
      const hidesRead = filter === "unread" || (filter === "all" && hideRead);
      setArticles((current) => {
        if ((read && hidesRead) || (!read && filter === "read")) {
          return current.filter((item) => item.id !== article.id);
        }
        return current.map((item) => (item.id === article.id ? { ...item, read } : item));
      });
      setSources((current) =>
        current.map((source) =>
          source.id === article.sourceId
            ? {
                ...source,
                unreadCount: Math.max(0, source.unreadCount + (read ? -1 : 1)),
              }
            : source,
        ),
      );
      setReader((current) =>
        current !== null && current.id === article.id ? { ...current, read } : current,
      );
    },
    [filter, hideRead],
  );

  const markArticleRead = useCallback(
    (article: Article) => {
      if (article.read) {
        return;
      }
      updateReadState(article, true);
      markRead(article.id).catch(() => {});
    },
    [updateReadState],
  );

  const toggleRead = async (article: Article) => {
    const nextRead = !article.read;
    updateReadState(article, nextRead);
    try {
      await setRead(article.id, nextRead);
    } catch (error) {
      setBanner(toAppError(error).message);
      await loadArticles();
      await loadSources();
    }
  };

  const handleReorder = async (ids: number[]) => {
    const byId = new Map(sources.map((source) => [source.id, source]));
    setSources(
      ids
        .map((id) => byId.get(id))
        .filter((source): source is Source => source !== undefined),
    );
    try {
      await reorderSources(ids);
    } catch (error) {
      setBanner(toAppError(error).message);
      await loadSources();
    }
  };

  const openArticle = async (article: Article) => {
    setReader(article);
    setReaderLoading(true);
    markArticleRead(article);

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

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || event.metaKey || event.ctrlKey || event.altKey) {
        return;
      }
      if (!eulaAccepted || addOpen || popularOpen || aboutOpen || licenseOpen || deleteDataOpen || reader !== null) {
        return;
      }
      const target = event.target;
      if (
        target instanceof HTMLElement &&
        target.closest("input, textarea, select, [contenteditable='true']") !== null
      ) {
        return;
      }

      const currentIndex = articles.findIndex((article) => article.id === focusedId);

      if (event.key === "j" || event.key === "k") {
        if (articles.length === 0) {
          return;
        }
        event.preventDefault();
        const nextIndex =
          event.key === "j"
            ? Math.min(currentIndex + 1, articles.length - 1)
            : Math.max(currentIndex - 1, 0);
        setFocusedId(articles[nextIndex].id);
        return;
      }

      if (focusedId === null) {
        return;
      }
      const article = articles.find((item) => item.id === focusedId);
      if (article === undefined) {
        return;
      }

      if (event.key === "o" || event.key === "Enter") {
        event.preventDefault();
        void openArticle(article);
      } else if (event.key === "m") {
        event.preventDefault();
        markArticleRead(article);
      } else if (event.key === "s") {
        event.preventDefault();
        void toggleStar(article);
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [addOpen, popularOpen, aboutOpen, licenseOpen, deleteDataOpen, eulaAccepted, articles, focusedId, markArticleRead, openArticle, reader, toggleStar]);

  useEffect(() => {
    if (focusedId === null) {
      return;
    }
    document
      .querySelector(`[data-article-id="${focusedId}"]`)
      ?.scrollIntoView({ block: "nearest" });
  }, [focusedId]);

  useEffect(() => {
    sidebarWidthRef.current = sidebarWidth;
  }, [sidebarWidth]);

  useEffect(() => () => document.body.classList.remove("sidebar-resizing"), []);

  const beginSidebarResize = (event: ReactPointerEvent<HTMLDivElement>) => {
    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    resizeOrigin.current = { x: event.clientX, width: sidebarWidth };
    setResizingSidebar(true);
    document.body.classList.add("sidebar-resizing");
  };

  const moveSidebarResize = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (!resizingSidebar) {
      return;
    }
    const next = clampSidebarWidth(
      resizeOrigin.current.width + event.clientX - resizeOrigin.current.x,
    );
    sidebarWidthRef.current = next;
    setSidebarWidth(next);
  };

  const endSidebarResize = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (!resizingSidebar) {
      return;
    }
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
    setResizingSidebar(false);
    document.body.classList.remove("sidebar-resizing");
    saveSidebarWidth(sidebarWidthRef.current);
  };

  const nudgeSidebar = (delta: number) => {
    const next = clampSidebarWidth(sidebarWidth + delta);
    setSidebarWidth(next);
    saveSidebarWidth(next);
  };

  const resetSidebarWidth = () => {
    setSidebarWidth(DEFAULT_SIDEBAR_WIDTH);
    saveSidebarWidth(DEFAULT_SIDEBAR_WIDTH);
  };

  const totalUnread = sources.reduce((total, source) => total + source.unreadCount, 0);

  const selectedSource = sources.find((source) => source.id === selectedSourceId) ?? null;

  return (
    <div
      className="app"
      style={{ "--sidebar-width": `${sidebarWidth}px` } as CSSProperties}
    >
      <SourceSidebar
        sources={sources}
        selectedId={selectedSourceId}
        filter={filter}
        refreshing={refreshing}
        onSelectSource={setSelectedSourceId}
        onSelectFilter={setFilter}
        onAdd={() => setAddOpen(true)}
        onExplorePopular={() => setPopularOpen(true)}
        onRefresh={() => void handleRefresh()}
        onRemove={(id) => void handleRemove(id)}
        onRename={(id, title) => void handleRename(id, title)}
        onMarkSourceRead={(id) => void handleMarkSourceRead(id)}
        onDeleteData={() => setDeleteDataOpen(true)}
        onReorder={(ids) => void handleReorder(ids)}
        refreshMinutes={refreshMinutes}
        onRefreshMinutesChange={(minutes) => {
          setRefreshMinutes(minutes);
          saveRefreshMinutes(minutes);
        }}
        hideRead={hideRead}
        onHideReadChange={(value) => {
          setHideRead(value);
          saveHideRead(value);
        }}
        dataBusy={dataBusy}
        onExportData={() => void handleExportData()}
        onImportData={() => void handleImportData()}
        onAbout={() => setAboutOpen(true)}
        onLicense={() => setLicenseOpen(true)}
      />

      <div
        className={`sidebar-resizer${resizingSidebar ? " is-resizing" : ""}`}
        role="separator"
        aria-orientation="vertical"
        aria-label="Resize sidebar"
        aria-valuemin={MIN_SIDEBAR_WIDTH}
        aria-valuemax={MAX_SIDEBAR_WIDTH}
        aria-valuenow={sidebarWidth}
        tabIndex={0}
        title="Drag to resize; double-click to reset"
        onPointerDown={beginSidebarResize}
        onPointerMove={moveSidebarResize}
        onPointerUp={endSidebarResize}
        onPointerCancel={endSidebarResize}
        onKeyDown={(event) => {
          if (event.key === "ArrowLeft") {
            event.preventDefault();
            nudgeSidebar(-16);
          } else if (event.key === "ArrowRight") {
            event.preventDefault();
            nudgeSidebar(16);
          }
        }}
        onDoubleClick={resetSidebarWidth}
      />

      <main className="main" ref={mainRef}>
        <header className="topbar">
          <div>
            <p className="eyebrow">{FILTER_LABELS[filter]}</p>
            <div className="topbar__heading">
              {selectedSource !== null && <SourceIcon source={selectedSource} />}
              <h1>{selectedSource?.title ?? "All sources"}</h1>
              {selectedSource !== null && <ProviderBadge provider={selectedSource.provider} />}
            </div>
          </div>
          <div className="topbar__tools">
            {totalUnread > 0 && (
              <button type="button" className="button" onClick={() => void handleMarkAllRead()}>
                Mark all read
              </button>
            )}
            <p className="topbar__count">
              {articlesLoading
                ? "Loading…"
                : `${articles.length} ${articles.length === 1 ? "article" : "articles"}`}
            </p>
          </div>
        </header>

        <div className="content">
          {refreshErrors.length > 0 && (
            <div className="banner banner--error" role="status">
              <div className="banner__body">
                <p className="banner__title">
                  Couldn’t refresh{" "}
                  {refreshErrors.length === 1
                    ? "1 source"
                    : `${refreshErrors.length} sources`}
                </p>
                <p className="banner__hint">
                  Your saved articles are still here. Check the source, or try again.
                </p>
                <ul>
                  {refreshErrors.map((error) => (
                    <li key={`${error.sourceId}-${error.message}`}>
                      <strong>{error.sourceTitle}:</strong> {error.message}
                    </li>
                  ))}
                </ul>
              </div>
              <div className="banner__actions">
                <button
                  type="button"
                  className="button"
                  onClick={() => void handleRefresh()}
                  disabled={refreshing}
                >
                  {refreshing ? "Trying…" : "Try again"}
                </button>
                <button type="button" className="button" onClick={() => setRefreshErrors([])}>
                  Dismiss
                </button>
              </div>
            </div>
          )}

          {notice !== null && (
            <div className="banner banner--success" role="status">
              <p>{notice}</p>
              <button type="button" className="button" onClick={() => setNotice(null)}>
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
            focusedId={focusedId}
            onOpen={(article) => void openArticle(article)}
            onToggleStar={(article) => void toggleStar(article)}
            onToggleRead={(article) => void toggleRead(article)}
          />
        </div>
      </main>

      {addOpen && (
        <AddSourcePanel
          onClose={() => setAddOpen(false)}
          onAdded={(source) => void handleAdded(source)}
        />
      )}

      {popularOpen && (
        <PopularFeedsPanel
          sources={sources}
          onClose={() => setPopularOpen(false)}
          onAdded={(source) => void handleAdded(source)}
        />
      )}

      {aboutOpen && <AboutPanel onClose={() => setAboutOpen(false)} />}

      {licenseOpen && <LicensePanel onClose={() => setLicenseOpen(false)} />}

      {deleteDataOpen && (
        <DeleteDataPanel
          onCancel={() => setDeleteDataOpen(false)}
          onConfirm={handleDeleteAllData}
        />
      )}

      {!eulaAccepted && (
        <EulaGate
          onAccept={() => {
            acceptEula();
            setEulaAccepted(true);
          }}
          onQuit={() => void quitApp()}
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
