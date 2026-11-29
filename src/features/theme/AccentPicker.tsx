import { ACCENTS, useAccent } from "./useAccent";

export default function AccentPicker() {
  const { accent, setAccent } = useAccent();

  return (
    <div className="accent-picker">
      <p className="accent-picker__label">Accent</p>
      <div className="accent-swatches" role="group" aria-label="Accent colour">
        {ACCENTS.map((option) => (
          <button
            key={option.id}
            type="button"
            className="accent-swatch"
            style={{ background: `var(--swatch-${option.id})` }}
            aria-label={option.label}
            aria-pressed={accent === option.id}
            title={option.label}
            onClick={() => setAccent(option.id)}
          />
        ))}
      </div>
    </div>
  );
}
