import type { ButtonHTMLAttributes, ReactNode } from "react";

export interface IconButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  label: string;
  active?: boolean;
  size?: "sm" | "md";
  children: ReactNode;
}

export function IconButton({
  label,
  active = false,
  size = "md",
  className = "",
  children,
  type = "button",
  ...rest
}: IconButtonProps) {
  const dim = size === "sm" ? "h-7 w-7" : "h-8 w-8";
  const tone = active
    ? "bg-[var(--bg-active)] text-[var(--text-primary)] border-[var(--border-hover)]"
    : "bg-transparent text-[var(--text-secondary)] border-transparent hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]";

  return (
    <button
      type={type}
      aria-label={label}
      title={label}
      className={`inline-flex items-center justify-center rounded-[6px] border cursor-pointer transition-colors duration-100 disabled:opacity-40 disabled:cursor-not-allowed ${dim} ${tone} ${className}`}
      {...rest}
    >
      {children}
    </button>
  );
}
