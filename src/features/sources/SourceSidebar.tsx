import { useState, type SubmitEvent } from "react";
import type { ArticleFilter, Source } from "../../lib/api";
import ProviderBadge from "../../components/ProviderBadge";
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
  onRefresh: () => void;
  onRemove: (id: number) => void;
  onRename: (id: number, title: string) => void;
}

const FILTERS: { value: ArticleFilter; label: string }[] = [
  { value: "all", label: "All" },
  { value: "unread", label: "Unread" },
  { value: "starred", label: "Starred" },
];

export default function SourceSidebar({
  sources,
  selectedId,
  filter,
  refreshing,
  onSelectSource,
  onSelectFilter,
  onAdd,
  onRefresh,
  onRemove,
  onRename,
}: Props) {
  const [editingId, setEditingId] = useState<number | null>(null);
  const [draft, setDraft] = useState("");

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
        <div>
          <p className="eyebrow">Local reader</p>
          <h1>News Aggregator</h1>
        </div>
        <button type="button" className="button button--primary" onClick={onAdd} aria-label="Add source">
          + Add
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
            <div className="sidebar__row" key={source.id}>
              <button
                type="button"
                className="nav-item nav-item--source"
                aria-pressed={selectedId === source.id}
                onClick={() => onSelectSource(source.id)}
              >
                <span className="nav-item__label">{source.title}</span>
                <ProviderBadge provider={source.provider} compact />
                {source.unreadCount > 0 && <span className="badge">{source.unreadCount}</span>}
              </button>
              <div className="source-actions">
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
        <ThemeToggle />
        <AccentPicker />
      </footer>
    </aside>
  );
}
