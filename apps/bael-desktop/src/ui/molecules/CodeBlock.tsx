import { useMemo } from "react";
import { FileText } from "lucide-react";
import { CopyTrigger } from "../atoms/CopyTrigger";

export interface CodeBlockProps {
  title?: string;
  subtitle?: string;
  content: string;
  language?: string;
  maxHeightClass?: string;
  highlightMarkdownHeaders?: boolean;
  showLineNumbers?: boolean;
}

function renderHighlightedLine(line: string, highlightMd: boolean): { className: string } {
  if (!highlightMd) {
    return { className: "text-[var(--text-primary)]" };
  }
  if (line.startsWith("# ")) {
    return { className: "text-[var(--accent-emerald)] font-semibold" };
  }
  if (line.startsWith("## ")) {
    return { className: "text-[var(--accent-cyan)] font-semibold" };
  }
  if (line.startsWith("> ")) {
    return { className: "text-[var(--accent-amber)]" };
  }
  if (line.startsWith("```")) {
    return { className: "text-[var(--text-muted)]" };
  }
  return { className: "text-[var(--text-primary)]" };
}

export function CodeBlock({
  title,
  subtitle,
  content,
  language,
  maxHeightClass = "h-full",
  highlightMarkdownHeaders = false,
  showLineNumbers = true,
}: CodeBlockProps) {
  const lines = useMemo(() => {
    const split = content.split("\n");
    return split;
  }, [content]);

  const previewLimit = 1200;
  const visibleLines = lines.length > previewLimit ? lines.slice(0, previewLimit) : lines;
  const hiddenLineCount = Math.max(0, lines.length - previewLimit);

  return (
    <div
      className={`flex flex-col min-h-0 rounded-[8px] bg-[var(--bg-canvas)] border border-[var(--border-subtle)] overflow-hidden ${maxHeightClass}`}
    >
      {title ? (
        <div className="flex items-center justify-between gap-2 px-3 py-1.5 bg-[var(--bg-panel)] border-b border-[var(--border-subtle)] shrink-0">
          <div className="flex items-center gap-2 min-w-0">
            <FileText size={13} className="shrink-0 text-[var(--accent-cyan)]" />
            <span className="font-mono-tabular text-[12px] text-[var(--text-primary)] truncate">
              {title}
            </span>
            {subtitle ? (
              <span className="font-mono-tabular text-[11px] text-[var(--text-muted)] truncate">
                {subtitle}
              </span>
            ) : null}
          </div>
          <div className="flex items-center gap-2 shrink-0">
            {language ? (
              <span className="font-mono-tabular text-[10px] uppercase tracking-wider text-[var(--text-muted)]">
                {language}
              </span>
            ) : null}
            <CopyTrigger text={content} size="sm" label="Copy" copiedLabel="Copied" variant="ghost" />
          </div>
        </div>
      ) : null}

      <div
        tabIndex={0}
        aria-label={title ? `${title} preview` : "Code preview"}
        className="flex-1 min-h-0 overflow-auto bael-scroll p-3 font-mono-tabular text-[12px] leading-[1.55]"
      >
        <pre className="m-0 whitespace-pre">
          {visibleLines.map((line, idx) => {
            const { className } = renderHighlightedLine(line, highlightMarkdownHeaders);
            return (
              <div key={idx} className="flex gap-3">
                {showLineNumbers ? (
                  <span
                    aria-hidden="true"
                    className="select-none w-9 shrink-0 text-right text-[var(--text-muted)]"
                  >
                    {idx + 1}
                  </span>
                ) : null}
                <span className={`min-w-0 ${className}`}>{line || " "}</span>
              </div>
            );
          })}
          {hiddenLineCount > 0 ? (
            <div className="mt-2 pt-2 border-t border-[var(--border-subtle)] text-[var(--accent-amber)]">
              ... {hiddenLineCount.toLocaleString("en-US")} additional lines omitted from live preview (Copy / Save includes 100% of output).
            </div>
          ) : null}
        </pre>
      </div>
    </div>
  );
}
