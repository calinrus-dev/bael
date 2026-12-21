import { useEffect, useId, useRef } from "react";

export interface CheckboxProps {
  checked: boolean;
  indeterminate?: boolean;
  onChange: (checked: boolean) => void;
  label?: string;
  ariaLabel?: string;
  disabled?: boolean;
  className?: string;
}

export function Checkbox({
  checked,
  indeterminate = false,
  onChange,
  label,
  ariaLabel,
  disabled = false,
  className = "",
}: CheckboxProps) {
  const inputRef = useRef<HTMLInputElement | null>(null);
  const generatedId = useId();

  useEffect(() => {
    if (inputRef.current) {
      inputRef.current.indeterminate = indeterminate;
    }
  }, [indeterminate]);

  if (!label) {
    return (
      <input
        ref={inputRef}
        id={generatedId}
        type="checkbox"
        className={`bael-checkbox ${className}`}
        checked={checked}
        disabled={disabled}
        aria-label={ariaLabel}
        onChange={(e) => onChange(e.target.checked)}
        onClick={(e) => e.stopPropagation()}
      />
    );
  }

  return (
    <label
      htmlFor={generatedId}
      className={`inline-flex items-center gap-2 select-none cursor-pointer text-[12px] text-[var(--text-secondary)] hover:text-[var(--text-primary)] ${
        disabled ? "opacity-50 cursor-not-allowed" : ""
      } ${className}`}
    >
      <input
        ref={inputRef}
        id={generatedId}
        type="checkbox"
        className="bael-checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
      />
      <span>{label}</span>
    </label>
  );
}
