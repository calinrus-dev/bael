import { useMemo, useRef, useState } from "react";
import { BookOpen, FileText, Hash } from "lucide-react";
import { formatNumber } from "../../lib/format";
import type { ProjectDocContent, ProjectDocSummary } from "../../lib/types";
import { Badge } from "../../ui/atoms/Badge";
import { CopyTrigger } from "../../ui/atoms/CopyTrigger";
import { BentoCard } from "../../ui/molecules/BentoCard";
import { CodeBlock } from "../../ui/molecules/CodeBlock";

export interface DocsPanelProps {
  docs: ProjectDocSummary[];
  selectedPath: string | null;
  onSelectDoc: (path: string) => void;
  docContent: ProjectDocContent | null;
  loading: boolean;
  error: string | null;
  expandedLayout: boolean;
}

interface MarkdownBlock {
  type: "h1" | "h2" | "h3" | "code" | "quote" | "list" | "paragraph";
  text: string;
  anchor?: string;
  lang?: string;
  items?: string[];
}

function headingAnchorId(text: string): string {
  return (
    "doc-h-" +
    text
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-+|-+$/g, "")
  );
}

function parseMarkdownBlocks(content: string): MarkdownBlock[] {
  const lines = content.replace(/\r\n/g, "\n").split("\n");
  const blocks: MarkdownBlock[] = [];
  let i = 0;

  while (i < lines.length) {
    const raw = lines[i] ?? "";
    const trimmed = raw.trim();

    if (!trimmed) {
      i += 1;
      continue;
    }

    if (trimmed.startsWith("```")) {
      const lang = trimmed.slice(3).trim();
      const codeLines: string[] = [];
      i += 1;
      while (i < lines.length && !(lines[i] ?? "").trim().startsWith("```")) {
        codeLines.push(lines[i] ?? "");
        i += 1;
      }
      i += 1;
      blocks.push({ type: "code", text: codeLines.join("\n"), lang });
      continue;
    }

    if (trimmed.startsWith("# ")) {
      const text = trimmed.slice(2).trim();
      blocks.push({ type: "h1", text, anchor: headingAnchorId(text) });
      i += 1;
      continue;
    }
    if (trimmed.startsWith("## ")) {
      const text = trimmed.slice(3).trim();
      blocks.push({ type: "h2", text, anchor: headingAnchorId(text) });
      i += 1;
      continue;
    }
    if (trimmed.startsWith("### ")) {
      const text = trimmed.slice(4).trim();
      blocks.push({ type: "h3", text, anchor: headingAnchorId(text) });
      i += 1;
      continue;
    }

    if (trimmed.startsWith("> ")) {
      const quoteLines: string[] = [];
      while (i < lines.length && (lines[i] ?? "").trim().startsWith("> ")) {
        quoteLines.push((lines[i] ?? "").trim().slice(2));
        i += 1;
      }
      blocks.push({ type: "quote", text: quoteLines.join(" ") });
      continue;
    }

    if (/^([-*]|\d+\.)\s+/.test(trimmed)) {
      const items: string[] = [];
      while (i < lines.length && /^([-*]|\d+\.)\s+/.test((lines[i] ?? "").trim())) {
        items.push((lines[i] ?? "").trim().replace(/^([-*]|\d+\.)\s+/, ""));
        i += 1;
      }
      blocks.push({ type: "list", text: "", items });
      continue;
    }

    const paraLines: string[] = [trimmed];
    i += 1;
    while (i < lines.length) {
      const next = (lines[i] ?? "").trim();
      if (
        !next ||
        next.startsWith("#") ||
        next.startsWith("```") ||
        next.startsWith("> ") ||
        /^([-*]|\d+\.)\s+/.test(next)
      ) {
        break;
      }
      paraLines.push(next);
      i += 1;
    }
    blocks.push({ type: "paragraph", text: paraLines.join(" ") });
  }

  return blocks;
}

function renderInlineMarkdown(text: string) {
  const parts = text.split(/(`[^`]+`|\*\*[^*]+\*\*)/g);
  return parts.map((part, idx) => {
    if (part.startsWith("`") && part.endsWith("`") && part.length >= 2) {
      return (
        <code
          key={idx}
          className="px-1 py-0.5 rounded-[4px] bg-[var(--bg-canvas)] border border-[var(--border-subtle)] font-mono-tabular text-[11.5px] text-[var(--accent-cyan)]"
        >
          {part.slice(1, -1)}
        </code>
      );
    }
    if (part.startsWith("**") && part.endsWith("**") && part.length >= 4) {
      return (
        <strong key={idx} className="font-semibold text-[var(--text-primary)]">
          {part.slice(2, -2)}
        </strong>
      );
    }
    return <span key={idx}>{part}</span>;
  });
}

export function DocsPanel({
  docs,
  selectedPath,
  onSelectDoc,
  docContent,
  loading,
  error,
  expandedLayout,
}: DocsPanelProps) {
  const [viewMode, setViewMode] = useState<"rendered" | "raw">("rendered");
  const viewerRef = useRef<HTMLDivElement | null>(null);

  const blocks = useMemo(
    () => (docContent ? parseMarkdownBlocks(docContent.content) : []),
    [docContent],
  );

  function handleJumpToHeading(heading: string) {
    setViewMode("rendered");
    const targetId = headingAnchorId(heading);
    window.requestAnimationFrame(() => {
      const el = viewerRef.current?.querySelector<HTMLElement>(`#${CSS.escape(targetId)}`);
      el?.scrollIntoView({ behavior: "smooth", block: "start" });
    });
  }

  return (
    <BentoCard
      title="Project Docs & Roadmaps"
      subtitle={
        docContent
          ? `${docContent.summary.path} · ${formatNumber(docContent.summary.lines)} lines`
          : `${docs.length} Markdown docs discovered`
      }
      icon={<BookOpen size={14} />}
      actions={
        <div className="flex items-center gap-1.5">
          <div className="flex items-center gap-0.5 p-0.5 rounded-[6px] bg-[var(--bg-panel)] border border-[var(--border-subtle)]">
            {(["rendered", "raw"] as const).map((mode) => (
              <button
                key={mode}
                type="button"
                aria-pressed={viewMode === mode}
                onClick={() => setViewMode(mode)}
                className={`h-6 px-2 rounded-[4px] text-[11px] font-medium cursor-pointer border-0 transition-colors ${
                  viewMode === mode
                    ? "bg-[var(--bg-active)] text-[var(--text-primary)]"
                    : "bg-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                }`}
              >
                {mode === "rendered" ? "Rendered" : "Raw"}
              </button>
            ))}
          </div>
          <CopyTrigger
            text={docContent?.content ?? ""}
            size="sm"
            variant="primary"
            label="Copy Doc"
            copiedLabel="Copied"
            disabled={!docContent}
          />
        </div>
      }
      className="h-full min-h-0"
      padded={false}
      bodyClassName="flex min-h-0 overflow-hidden"
    >
      {/* Left Docs Sidebar */}
      <aside
        aria-label="Discovered project documentation"
        className={`shrink-0 border-r border-[var(--border-subtle)] bg-[var(--bg-panel)] flex flex-col min-h-0 ${
          expandedLayout ? "w-64" : "w-44"
        }`}
      >
        <div className="px-2.5 py-2 border-b border-[var(--border-subtle)] text-[10px] font-semibold uppercase tracking-[0.07em] text-[var(--text-muted)]">
          Documents ({docs.length})
        </div>
        <div className="flex-1 min-h-0 overflow-y-auto bael-scroll p-1.5 flex flex-col gap-1">
          {docs.length === 0 ? (
            <div className="p-3 text-[11.5px] text-[var(--text-muted)]">
              No Markdown documentation files discovered.
            </div>
          ) : (
            docs.map((doc) => {
              const active = doc.path === selectedPath;
              return (
                <button
                  key={doc.path}
                  type="button"
                  aria-current={active ? "true" : undefined}
                  onClick={() => onSelectDoc(doc.path)}
                  className={`flex flex-col gap-0.5 text-left px-2 py-1.5 rounded-[6px] border cursor-pointer transition-colors ${
                    active
                      ? "bg-[var(--bg-active)] border-[var(--border-hover)] text-[var(--text-primary)]"
                      : "bg-transparent border-transparent text-[var(--text-secondary)] hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
                  }`}
                >
                  <div className="flex items-center justify-between gap-1.5 min-w-0">
                    <span className="inline-flex items-center gap-1 font-mono-tabular text-[11.5px] font-medium truncate">
                      <FileText size={11} className="shrink-0 text-[var(--accent-amber)]" />
                      <span className="truncate">{doc.path}</span>
                    </span>
                    <span className="font-mono-tabular text-[10px] text-[var(--text-muted)] shrink-0">
                      {doc.lines}L
                    </span>
                  </div>
                  <span className="text-[10.5px] text-[var(--text-muted)] truncate">
                    {doc.title}
                  </span>
                </button>
              );
            })
          )}
        </div>
      </aside>

      {/* Main Viewer + Heading Jump List */}
      <div className="flex-1 min-w-0 min-h-0 flex flex-col">
        {docContent && docContent.summary.headings.length > 0 ? (
          <div className="flex flex-wrap items-center gap-1.5 px-3 py-2 border-b border-[var(--border-subtle)] bg-[var(--bg-panel)] shrink-0">
            <span className="inline-flex items-center gap-1 text-[10px] font-semibold uppercase tracking-[0.06em] text-[var(--text-muted)] mr-1">
              <Hash size={11} />
              Jump
            </span>
            {docContent.summary.headings.map((h) => (
              <button
                key={h}
                type="button"
                onClick={() => handleJumpToHeading(h)}
                className="h-5 px-2 rounded-[5px] bg-[var(--bg-card)] border border-[var(--border-subtle)] hover:border-[var(--accent-cyan-border)] text-[11px] text-[var(--text-secondary)] hover:text-[var(--text-primary)] cursor-pointer transition-colors truncate max-w-[200px]"
                title={h}
              >
                {h}
              </button>
            ))}
          </div>
        ) : null}

        {error ? (
          <div className="m-3 rounded-[6px] border border-[var(--accent-coral-border)] bg-[var(--accent-coral-soft)] px-3 py-2 text-[12px] text-[#fda4af]">
            {error}
          </div>
        ) : null}

        {loading && !docContent ? (
          <div className="flex-1 flex items-center justify-center text-[12px] text-[var(--text-muted)]">
            Loading document...
          </div>
        ) : !docContent ? (
          <div className="flex-1 flex items-center justify-center text-[12px] text-[var(--text-muted)]">
            Select a Markdown document to inspect.
          </div>
        ) : viewMode === "raw" ? (
          <div className="flex-1 min-h-0 p-2.5">
            <CodeBlock
              title={docContent.summary.path}
              content={docContent.content}
              language="markdown"
              highlightMarkdownHeaders
            />
          </div>
        ) : (
          <div
            ref={viewerRef}
            tabIndex={0}
            aria-label={`${docContent.summary.path} rendered markdown`}
            className="flex-1 min-h-0 overflow-y-auto bael-scroll p-4 flex flex-col gap-3"
          >
            {blocks.map((block, idx) => {
              switch (block.type) {
                case "h1":
                  return (
                    <h2
                      key={idx}
                      id={block.anchor}
                      className="m-0 pb-1.5 border-b border-[var(--border-subtle)] text-[17px] font-semibold text-[var(--accent-emerald)] scroll-mt-3"
                    >
                      {block.text}
                    </h2>
                  );
                case "h2":
                  return (
                    <h3
                      key={idx}
                      id={block.anchor}
                      className="m-0 pt-1 text-[14px] font-semibold text-[var(--accent-cyan)] scroll-mt-3"
                    >
                      {block.text}
                    </h3>
                  );
                case "h3":
                  return (
                    <h4
                      key={idx}
                      id={block.anchor}
                      className="m-0 text-[13px] font-semibold text-[var(--text-primary)] scroll-mt-3"
                    >
                      {block.text}
                    </h4>
                  );
                case "quote":
                  return (
                    <blockquote
                      key={idx}
                      className="m-0 pl-3 py-1.5 border-l-2 border-[var(--accent-amber)] bg-[var(--bg-panel)] rounded-r-[6px] text-[12px] text-[var(--text-secondary)]"
                    >
                      {renderInlineMarkdown(block.text)}
                    </blockquote>
                  );
                case "code":
                  return (
                    <div
                      key={idx}
                      className="rounded-[7px] bg-[var(--bg-canvas)] border border-[var(--border-subtle)] overflow-hidden"
                    >
                      {block.lang ? (
                        <div className="px-2.5 py-1 bg-[var(--bg-panel)] border-b border-[var(--border-subtle)] flex items-center justify-between">
                          <Badge tone="neutral" mono>
                            {block.lang}
                          </Badge>
                        </div>
                      ) : null}
                      <pre
                        tabIndex={0}
                        aria-label={block.lang ? `${block.lang} code block` : "Code block"}
                        className="m-0 p-2.5 overflow-x-auto bael-scroll font-mono-tabular text-[11.5px] leading-relaxed text-[var(--text-primary)]"
                      >
                        {block.text}
                      </pre>
                    </div>
                  );
                case "list":
                  return (
                    <ul
                      key={idx}
                      className="m-0 pl-4 flex flex-col gap-1 text-[12.5px] text-[var(--text-secondary)]"
                    >
                      {(block.items ?? []).map((item, liIdx) => (
                        <li key={liIdx}>{renderInlineMarkdown(item)}</li>
                      ))}
                    </ul>
                  );
                default:
                  return (
                    <p
                      key={idx}
                      className="m-0 text-[12.5px] leading-relaxed text-[var(--text-secondary)]"
                    >
                      {renderInlineMarkdown(block.text)}
                    </p>
                  );
              }
            })}
          </div>
        )}
      </div>
    </BentoCard>
  );
}
