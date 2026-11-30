import { useEffect, useState } from "react";
import { toAppError } from "../../lib/api";

interface Props {
  onCancel: () => void;
  onConfirm: () => Promise<void>;
}

export default function DeleteDataPanel({ onCancel, onConfirm }: Props) {
  const [deleting, setDeleting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !deleting) {
        onCancel();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [deleting, onCancel]);

  const confirm = async () => {
    setDeleting(true);
    setError(null);
    try {
      await onConfirm();
    } catch (failure) {
      setError(toAppError(failure).message);
      setDeleting(false);
    }
  };

  return (
    <div
      className="modal-backdrop"
      role="presentation"
      onClick={(event) => {
        if (event.target === event.currentTarget && !deleting) {
          onCancel();
        }
      }}
    >
      <div
        className="modal modal--danger"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="delete-data-title"
        aria-describedby="delete-data-description"
      >
        <header className="delete-data__header">
          <span className="delete-data__icon" aria-hidden="true">
            !
          </span>
          <div>
            <p className="eyebrow">Danger zone</p>
            <h2 id="delete-data-title">Delete all app data?</h2>
          </div>
        </header>

        <div className="delete-data__body">
          <p id="delete-data-description">
            This permanently removes everything LenzFeede stores on this Mac:
          </p>
          <ul>
            <li>Every source and downloaded article</li>
            <li>All read, unread and starred history</li>
            <li>Theme, accent, sidebar size and other preferences</li>
          </ul>
          <p className="delete-data__warning">
            This cannot be undone. Exported JSON backup files are separate files and are
            not deleted.
          </p>
          <p>If you want a copy, cancel and export a backup first.</p>
          {error !== null && (
            <p className="delete-data__error" role="alert">
              {error}
            </p>
          )}
        </div>

        <footer className="delete-data__footer">
          <button type="button" className="button" onClick={onCancel} disabled={deleting}>
            Cancel
          </button>
          <button
            type="button"
            className="button button--danger"
            onClick={() => void confirm()}
            disabled={deleting}
          >
            {deleting ? "Deleting…" : "Delete everything"}
          </button>
        </footer>
      </div>
    </div>
  );
}
