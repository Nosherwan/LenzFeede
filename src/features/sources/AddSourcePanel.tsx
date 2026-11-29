import { useState, type SubmitEvent } from "react";
import { addSource, toAppError, type Source } from "../../lib/api";
import ProviderBadge from "../../components/ProviderBadge";
import { useSourcePreview } from "./useSourcePreview";

interface Props {
  onClose: () => void;
  onAdded: (source: Source) => void;
}

export default function AddSourcePanel({ onClose, onAdded }: Props) {
  const [url, setUrl] = useState("");
  const [submitted, setSubmitted] = useState<string | null>(null);
  const [adding, setAdding] = useState(false);
  const [addError, setAddError] = useState<string | null>(null);
  const { state, preview } = useSourcePreview();

  const runPreview = (value: string) => {
    const trimmed = value.trim();
    if (trimmed === "") {
      return;
    }
    setSubmitted(trimmed);
    setAddError(null);
    void preview(trimmed);
  };

  const handleSubmit = (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault();
    runPreview(url);
  };

  const handleAdd = async () => {
    if (submitted === null) {
      return;
    }
    setAdding(true);
    setAddError(null);
    try {
      const source = await addSource(submitted);
      onAdded(source);
      onClose();
    } catch (error) {
      setAddError(toAppError(error).message);
    } finally {
      setAdding(false);
    }
  };

  return (
    <div
      className="modal-backdrop"
      role="presentation"
      onClick={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <div className="modal" role="dialog" aria-modal="true" aria-labelledby="add-source-title">
        <header className="modal__header">
          <h2 id="add-source-title">Add a source</h2>
          <button type="button" className="icon-button" onClick={onClose} aria-label="Close">
            ×
          </button>
        </header>

        <form className="add-form" onSubmit={handleSubmit}>
          <label className="field">
            <span>Website address</span>
            <input
              value={url}
              onChange={(event) => setUrl(event.target.value)}
              placeholder="https://example.com"
              autoFocus
              spellCheck={false}
            />
          </label>
          <button
            type="submit"
            className="button button--primary"
            disabled={state.status === "loading" || url.trim() === ""}
          >
            {state.status === "loading" ? "Checking…" : "Preview"}
          </button>
        </form>

        <section className="preview" aria-live="polite">
          {state.status === "idle" && (
            <p className="preview__hint">
              Enter a blog or feed address and preview what will be added. Nothing is saved until
              you press Add.
            </p>
          )}

          {state.status === "loading" && (
            <div className="preview__loading">
              <span className="spinner" aria-hidden="true" />
              <p>Looking for a feed…</p>
            </div>
          )}

          {state.status === "error" && (
            <div className="preview__error" role="alert">
              <p>{state.message}</p>
              <button
                type="button"
                className="button"
                onClick={() => runPreview(submitted ?? url)}
              >
                Retry
              </button>
            </div>
          )}

          {state.status === "success" && (
            <div className="preview__result">
              <h3>{state.preview.title}</h3>
              {state.preview.provider !== "direct" && (
                <p className="preview__notice">
                  <ProviderBadge provider={state.preview.provider} />
                  <span>Direct feed unavailable — articles are fetched through this search index.</span>
                </p>
              )}
              <p className="preview__feed">
                <span>Feed</span>
                <code>{state.preview.feedUrl}</code>
              </p>

              <ul className="preview__articles">
                {state.preview.articles.map((article) => (
                  <li key={`${article.title}-${article.publishedAt ?? "none"}`}>
                    {article.imageUrl ? (
                      <img src={article.imageUrl} alt="" loading="lazy" />
                    ) : (
                      <span className="preview__thumb" aria-hidden="true" />
                    )}
                    <span>{article.title}</span>
                  </li>
                ))}
                {state.preview.articles.length === 0 && <li>This feed has no articles yet.</li>}
              </ul>

              <button
                type="button"
                className="button button--primary"
                onClick={handleAdd}
                disabled={adding}
              >
                {adding ? "Adding…" : "Add"}
              </button>
              {addError !== null && (
                <p className="preview__error-text" role="alert">
                  {addError}
                </p>
              )}
            </div>
          )}
        </section>
      </div>
    </div>
  );
}
