import { useState } from "react";
import licenseText from "../../../LICENSE.txt?raw";

interface Props {
  onAccept: () => void;
  onQuit: () => void;
}

export default function EulaGate({ onAccept, onQuit }: Props) {
  const [agreed, setAgreed] = useState(false);

  return (
    <div className="modal-backdrop eula-gate" role="presentation">
      <div
        className="modal modal--eula"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="eula-gate-title"
        aria-describedby="eula-gate-description"
      >
        <header className="eula__header">
          <img className="eula__icon" src="/lenzfeede.png" alt="" width={46} height={46} />
          <div>
            <p className="eyebrow">License agreement</p>
            <h2 id="eula-gate-title">Before you use LenzFeede</h2>
          </div>
        </header>

        <p className="eula__summary" id="eula-gate-description">
          LenzFeede is free to install and use for personal use, provided as is with no
          warranty and no guarantee of support or updates. Resale and redistribution are
          not permitted. Review the agreement below before continuing.
        </p>

        <div className="eula__scroll">
          <pre className="license__text">{licenseText}</pre>
        </div>

        <label className="eula__accept">
          <input
            type="checkbox"
            checked={agreed}
            onChange={(event) => setAgreed(event.target.checked)}
          />
          <span>
            I have read and agree to the LenzFeede End User License Agreement. I understand
            that the software is provided as is and that the author accepts no liability to
            the maximum extent permitted by law.
          </span>
        </label>

        <footer className="eula__footer">
          <button type="button" className="button" onClick={onQuit}>
            Quit
          </button>
          <button
            type="button"
            className="button button--primary"
            onClick={onAccept}
            disabled={!agreed}
          >
            I agree and continue
          </button>
        </footer>
      </div>
    </div>
  );
}
