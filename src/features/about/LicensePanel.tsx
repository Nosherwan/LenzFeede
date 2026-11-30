import { useEffect } from "react";
import licenseText from "../../../LICENSE.txt?raw";

interface Props {
  onClose: () => void;
}

export default function LicensePanel({ onClose }: Props) {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        onClose();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [onClose]);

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
      <div
        className="modal modal--license"
        role="dialog"
        aria-modal="true"
        aria-labelledby="license-title"
      >
        <header className="modal__header">
          <div>
            <p className="eyebrow">Legal</p>
            <h2 id="license-title">Freeware EULA</h2>
            <p className="modal__subtitle">LenzFeede End User License Agreement · Copyright © 2026 nosh</p>
          </div>
          <button type="button" className="icon-button" onClick={onClose} aria-label="Close">
            ×
          </button>
        </header>

        <div className="license__body">
          <p className="license__summary">
            LenzFeede is free to install and use under a personal, non-transferable
            license. It is provided as is, with no warranty and no guarantee of support or
            future updates. Resale or redistribution is not permitted. To the maximum
            extent permitted by law, the author accepts no liability for bugs, data loss,
            or other damages arising from its use.
          </p>
          <pre className="license__text">{licenseText}</pre>
        </div>

        <footer className="license__footer">
          <button type="button" className="button button--primary" onClick={onClose}>
            Close
          </button>
        </footer>
      </div>
    </div>
  );
}
