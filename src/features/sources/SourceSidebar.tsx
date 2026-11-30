import { useRef, useState, type DragEvent, type SubmitEvent } from "react";
import type { ArticleFilter, Source } from "../../lib/api";
import type { RefreshMinutes } from "../../lib/preferences";
import ProviderBadge from "../../components/ProviderBadge";
import SourceIcon from "../../components/SourceIcon";
import AccentPicker from "../theme/AccentPicker";
import ThemeToggle from "../theme/ThemeToggle";

interface Props {
  sources: Source[];
  selectedId: number | null;
  filter: ArticleFilter;
  refreshing: boolean;
  onSelectSource: (id: number | null) => void;
  onSelectFilter: (filter: ArticleFilter) => void;
  onAdd: () => void;
  onExplorePopular: () => void;
  onRefresh: () => void;
  onRemove: (id: number) => void;
  onRename: (id: number, title: string) => void;
  onMarkSourceRead: (id: number) => void;
  onDeleteData: () => void;
  onReorder: (ids: number[]) => void;
  refreshMinutes: RefreshMinutes;
  onRefreshMinutesChange: (minutes: RefreshMinutes) => void;
  hideRead: boolean;
  onHideReadChange: (value: boolean) => void;
  dataBusy: boolean;
  onExportData: () => void;
  onImportData: () => void;
  onAbout: () => void;
  onLicense: () => void;
}

const FILTERS: { value: ArticleFilter; label: string }[] = [
  { value: "all", label: "All" },
  { value: "unread", label: "Unread" },
  { value: "starred", label: "Starred" },
  { value: "read", label: "Read" },
];

export default function SourceSidebar({
  sources,
  selectedId,
  filter,
  refreshing,
  onSelectSource,
  onSelectFilter,
  onAdd,
  onExplorePopular,
  onRefresh,
  onRemove,
  onRename,
  onMarkSourceRead,
  onDeleteData,
  onReorder,
  refreshMinutes,
  onRefreshMinutesChange,
  hideRead,
  onHideReadChange,
  dataBusy,
  onExportData,
  onImportData,
  onAbout,
  onLicense,
}: Props) {
  const [editingId, setEditingId] = useState<number | null>(null);
  const [draft, setDraft] = useState("");
  const [dragId, setDragId] = useState<number | null>(null);
  const [overId, setOverId] = useState<number | null>(null);
  const dragIdRef = useRef<number | null>(null);

  const handleDrop = (event: DragEvent<HTMLDivElement>, targetId: number) => {
    event.preventDefault();
    const dropped = Number(event.dataTransfer?.getData("text/plain"));
    const sourceId = dragIdRef.current ?? (Number.isFinite(dropped) ? dropped : dragId);
    if (sourceId !== null && sourceId !== targetId) {
      const from = sources.findIndex((source) => source.id === sourceId);
      const to = sources.findIndex((source) => source.id === targetId);
      if (from >= 0 && to >= 0) {
        const next = [...sources];
        const [moved] = next.splice(from, 1);
        next.splice(to, 0, moved);
        onReorder(next.map((source) => source.id));
      }
    }
    dragIdRef.current = null;
    setDragId(null);
    setOverId(null);
  };

  const startRename = (source: Source) => {
    setEditingId(source.id);
    setDraft(source.title);
  };

  const submitRename = (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (editingId === null) {
      return;
    }
    const title = draft.trim();
    if (title !== "") {
      onRename(editingId, title);
    }
    setEditingId(null);
  };

  return (
    <aside className="sidebar">
      <div className="sidebar__brand">
        <div className="sidebar__brand-id">
          <img
            className="sidebar__brand-icon"
            src="/lenzfeede.png"
            alt=""
            width={30}
            height={30}
          />
          <div>
            <p className="eyebrow">Local reader</p>
            <h1>LenzFeede</h1>
          </div>
        </div>
        <button type="button" className="button button--primary" onClick={onAdd} aria-label="Add source">
          +<span className="sidebar__add-label"> Add</span>
        </button>
      </div>

      <nav className="filters" aria-label="Article filters">
        {FILTERS.map((option) => (
          <button
            key={option.value}
            type="button"
            className="nav-item"
            aria-pressed={filter === option.value}
            onClick={() => onSelectFilter(option.value)}
          >
            {option.label}
          </button>
        ))}
      </nav>

      <button type="button" className="sidebar__explore" onClick={onExplorePopular}>
        <span className="sidebar__explore-icon" aria-hidden="true">
          ✦
        </span>
        <span className="sidebar__explore-copy">
          <span className="sidebar__explore-title">Popular feeds</span>
          <span className="sidebar__explore-hint">Top 100 from Feeder</span>
        </span>
        <span className="sidebar__explore-arrow" aria-hidden="true">
          →
        </span>
      </button>

      <section className="sidebar__section">
        <header className="sidebar__section-head">
          <h2>Sources</h2>
          <button
            type="button"
            className="icon-button"
            onClick={onRefresh}
            disabled={refreshing}
            aria-label="Refresh feeds"
          >
            {refreshing ? <span className="spinner" aria-hidden="true" /> : "Refresh"}
          </button>
        </header>

        <button
          type="button"
          className="nav-item nav-item--source"
          aria-pressed={selectedId === null}
          onClick={() => onSelectSource(null)}
        >
          <span>All sources</span>
          <span className="badge">{sources.reduce((total, source) => total + source.unreadCount, 0)}</span>
        </button>

        {sources.map((source) =>
          editingId === source.id ? (
            <form key={source.id} className="rename-form" onSubmit={submitRename}>
              <input
                value={draft}
                onChange={(event) => setDraft(event.target.value)}
                autoFocus
                aria-label={`Rename ${source.title}`}
                onBlur={() => setEditingId(null)}
              />
            </form>
          ) : (
            <div
              className={`sidebar__row${selectedId === source.id ? " is-selected" : ""}${
                dragId === source.id ? " is-dragging" : ""
              }${overId === source.id && dragId !== source.id ? " is-drop-target" : ""}`}
              key={source.id}
              data-source-id={source.id}
              draggable
              onDragStart={(event) => {
                dragIdRef.current = source.id;
                setDragId(source.id);
                if (event.dataTransfer) {
                  event.dataTransfer.effectAllowed = "move";
                  event.dataTransfer.setData("text/plain", String(source.id));
                }
              }}
              onDragEnter={(event) => event.preventDefault()}
              onDragOver={(event) => {
                event.preventDefault();
                if (event.dataTransfer) {
                  event.dataTransfer.dropEffect = "move";
                }
                if (dragId !== null && dragId !== source.id) {
                  setOverId(source.id);
                }
              }}
              onDragLeave={() => setOverId((current) => (current === source.id ? null : current))}
              onDrop={(event) => handleDrop(event, source.id)}
              onDragEnd={() => {
                dragIdRef.current = null;
                setDragId(null);
                setOverId(null);
              }}
            >
              <span className="drag-handle" aria-hidden="true">
                ⋮⋮
              </span>
              <button
                type="button"
                className="nav-item nav-item--source"
                aria-pressed={selectedId === source.id}
                onClick={() => onSelectSource(source.id)}
              >
                <SourceIcon source={source} />
                <span className="nav-item__label">{source.title}</span>
                <ProviderBadge provider={source.provider} compact />
                {source.unreadCount > 0 && <span className="badge">{source.unreadCount}</span>}
              </button>
              <div className="source-actions">
                {source.unreadCount > 0 && (
                  <button
                    type="button"
                    className="icon-button"
                    aria-label={`Mark ${source.title} as read`}
                    title="Mark all as read"
                    onClick={() => onMarkSourceRead(source.id)}
                  >
                    ✓
                  </button>
                )}
                <button
                  type="button"
                  className="icon-button"
                  aria-label={`Rename ${source.title}`}
                  onClick={() => startRename(source)}
                >
                  Edit
                </button>
                <button
                  type="button"
                  className="icon-button"
                  aria-label={`Remove ${source.title}`}
                  onClick={() => onRemove(source.id)}
                >
                  ×
                </button>
              </div>
            </div>
          ),
        )}

        {sources.length === 0 && <p className="sidebar__empty">No sources yet.</p>}
      </section>

      <footer className="sidebar__footer">
        <section className="sidebar__settings" aria-labelledby="settings-title">
          <h2 className="sidebar__settings-title" id="settings-title">
            Settings
          </h2>

          <div className="sidebar__setting">
            <span>Refresh now</span>
            <button
              type="button"
              className="icon-button"
              onClick={onRefresh}
              disabled={refreshing}
              aria-label="Refresh feeds now"
            >
              {refreshing ? <span className="spinner" aria-hidden="true" /> : "Refresh"}
            </button>
          </div>

          <label className="sidebar__check">
            <input
              type="checkbox"
              checked={hideRead}
              onChange={(event) => onHideReadChange(event.target.checked)}
            />
            <span>Hide read in All</span>
          </label>

          <label className="sidebar__select">
            <span>Auto-refresh</span>
            <select
              value={refreshMinutes}
              onChange={(event) =>
                onRefreshMinutesChange(Number(event.target.value) as RefreshMinutes)
              }
            >
              <option value={0}>Off</option>
              <option value={15}>15 min</option>
              <option value={30}>30 min</option>
              <option value={60}>60 min</option>
            </select>
          </label>

          <div className="sidebar__setting">
            <span>Backup</span>
            <div className="sidebar__data-actions">
              <button
                type="button"
                className="icon-button"
                onClick={onExportData}
                disabled={dataBusy}
                aria-label="Export data"
                title="Export sources and articles to a JSON file"
              >
                Export
              </button>
              <button
                type="button"
                className="icon-button"
                onClick={onImportData}
                disabled={dataBusy}
                aria-label="Import data"
                title="Add missing sources and articles from a backup"
              >
                Import
              </button>
            </div>
          </div>
        </section>

        <ThemeToggle />
        <AccentPicker />

        <div className="sidebar__danger">
          <p className="sidebar__danger-title">Danger zone</p>
          <button
            type="button"
            className="button button--danger sidebar__clear"
            onClick={onDeleteData}
          >
            Delete all app data
          </button>
          <p className="sidebar__danger-hint">
            Removes sources, articles and settings. Cannot be undone.
          </p>
        </div>

        <div className="sidebar__meta-links">
          <button type="button" className="sidebar__about" onClick={onAbout}>
            <img src="/lenzfeede.png" alt="" width={16} height={16} />
            <span>About LenzFeede</span>
          </button>
          <button type="button" className="sidebar__about" onClick={onLicense}>
            License
          </button>
        </div>
        <p className="sidebar__hint">j/k move · o open · m read · s star</p>
      </footer>
    </aside>
  );
}
