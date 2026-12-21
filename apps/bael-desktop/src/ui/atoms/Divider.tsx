export interface DividerProps {
  orientation?: "horizontal" | "vertical";
  className?: string;
}

export function Divider({ orientation = "horizontal", className = "" }: DividerProps) {
  if (orientation === "vertical") {
    return <span aria-hidden="true" className={`inline-block w-px self-stretch bg-[var(--border-subtle)] ${className}`} />;
  }
  return <hr className={`border-0 h-px w-full bg-[var(--border-subtle)] my-0 ${className}`} />;
}
