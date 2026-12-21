import { useEffect, useMemo, useState } from "react";
import { Braces, ChevronDown, Code2, Search } from "lucide-react";
import { LANGUAGE_META, SYMBOL_KIND_META } from "../../lib/format";
import { outlineFile, sliceSymbol } from "../../lib/ipc";
import type { FileEntry, FileOutline, SymbolItem, SymbolSlice } from "../../lib/types";
import { Badge } from "../../ui/atoms/Badge";
import { CopyTrigger } from "../../ui/atoms/CopyTrigger";
import { Input } from "../../ui/atoms/Input";
import { CodeBlock } from "../../ui/molecules/CodeBlock";

export interface AstPanelProps {
  root: string;
  files: FileEntry[];
  selectedFile: string | null;
  onSelectFile: (path: string) => void;
}

export function AstPanel({ root, files, selectedFile, onSelectFile }: AstPanelProps) {
  const [outline, setOutline] = useState<FileOutline | null>(null);
  const [outlineError, setOutlineError] = useState<string | null>(null);
  const [loadingOutline, setLoadingOutline] = useState(false);

  const [symbolQuery, setSymbolQuery] = useState("");
  const [selectedSymbol, setSelectedSymbol] = useState<SymbolItem | null>(null);
  const [slice, setSlice] = useState<SymbolSlice | null>(null);
  const [sliceError, setSliceError] = useState<string | null>(null);

  useEffect(() => {
    if (!root || !selectedFile) {
      setOutline(null);
      setSelectedSymbol(null);
      setSlice(null);
      return;
    }

    let cancelled = false;
    setLoadingOutline(true);
    setOutlineError(null);
    setSymbolQuery("");

    void outlineFile(root, selectedFile)
      .then((res) => {
        if (cancelled) return;
        setOutline(res);
        setSelectedSymbol(res.symbols[0] ?? null);
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setOutline(null);
          setSelectedSymbol(null);
          setOutlineError(err instanceof Error ? err.message : String(err));
        }
      })
      .finally(() => {
        if (!cancelled) setLoadingOutline(false);
      });

    return () => {
      cancelled = true;
    };
  }, [root, selectedFile]);

  useEffect(() => {
    if (!root || !selectedFile || !selectedSymbol) {
      setSlice(null);
      setSliceError(null);
      return;
    }

    let cancelled = false;
    setSliceError(null);

    void sliceSymbol(root, selectedFile, selectedSymbol.qualified_name)
      .then((slices) => {
        if (!cancelled) {
          setSlice(slices[0] ?? null);
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setSlice(null);
          setSliceError(err instanceof Error ? err.message : String(err));
        }
      });

    return () => {
      cancelled = true;
    };
  }, [root, selectedFile, selectedSymbol]);

  const filteredSymbols = useMemo(() => {
    const syms = outline?.symbols ?? [];
    const q = symbolQuery.trim().toLowerCase();
    if (!q) return syms;
    return syms.filter(
      (s) =>
        s.name.toLowerCase().includes(q) ||
        s.qualified_name.toLowerCase().includes(q) ||
        s.kind.toLowerCase().includes(q) ||
        s.signature.toLowerCase().includes(q),
    );
  }, [outline, symbolQuery]);

  const langMeta = outline ? LANGUAGE_META[outline.language] : null;

  return (
    <div className="flex flex-col h-full min-h-0 gap-2.5">
      {/* File Picker + Metadata */}
      <div className="flex flex-col gap-2 shrink-0">
        <div className="relative flex items-center">
          <label htmlFor="bael-ast-file-select" className="sr-only">
            File to outline
          </label>
          <select
            id="bael-ast-file-select"
            value={selectedFile ?? ""}
            onChange={(e) => {
              if (e.target.value) onSelectFile(e.target.value);
            }}
            className="appearance-none w-full h-8 pl-2.5 pr-8 rounded-[6px] bg-[var(--bg-panel)] border border-[var(--border-subtle)] hover:border-[var(--border-hover)] text-[12px] font-mono-tabular text-[var(--text-primary)] cursor-pointer focus:border-[var(--accent-cyan)]"
          >
            {files.map((f) => (
              <option key={f.path} value={f.path} className="bg-[#0f131a] text-[#eef2f8]">
                {f.path}
              </option>
            ))}
          </select>
          <ChevronDown
            size={13}
            className="pointer-events-none absolute right-2.5 text-[var(--text-muted)]"
          />
        </div>

        <div className="flex items-center justify-between gap-2">
          <Input
            value={symbolQuery}
            onChange={(e) => setSymbolQuery(e.target.value)}
            placeholder="Filter symbols (fn, struct, shader...)"
            icon={<Search size={13} />}
            className="flex-1"
            aria-label="Filter AST symbols"
          />
          {langMeta ? (
            <Badge tone="cyan" mono>
              {langMeta.short}
            </Badge>
          ) : null}
          <Badge tone="neutral" mono>
            {outline ? `${outline.symbols.length} sym` : "0 sym"}
          </Badge>
        </div>
      </div>

      {outlineError ? (
        <div className="rounded-[6px] border border-[var(--accent-coral-border)] bg-[var(--accent-coral-soft)] px-2.5 py-2 text-[12px] text-[var(--accent-coral)] shrink-0">
          {outlineError}
        </div>
      ) : null}

      {/* Symbol List */}
      <div
        aria-label="Extracted AST symbols"
        className="flex-1 min-h-[120px] max-h-[44%] overflow-y-auto bael-scroll rounded-[8px] bg-[var(--bg-panel)] border border-[var(--border-subtle)] divide-y divide-[var(--border-subtle)]"
      >
        {loadingOutline ? (
          <div className="p-3 text-[12px] text-[var(--text-muted)]">Parsing AST outline...</div>
        ) : filteredSymbols.length === 0 ? (
          <div className="flex flex-col items-center justify-center gap-1.5 py-7 px-4 text-center text-[12px] text-[var(--text-muted)]">
            <Braces size={16} />
            <span>
              {outline && outline.symbols.length === 0
                ? "No structural AST symbols extracted for this file type."
                : "No symbols match your filter."}
            </span>
          </div>
        ) : (
          filteredSymbols.map((sym) => {
            const active =
              selectedSymbol?.qualified_name === sym.qualified_name &&
              selectedSymbol?.range.start === sym.range.start;
            const kindMeta = SYMBOL_KIND_META[sym.kind];
            const lineSpan = sym.range.end - sym.range.start + 1;
            return (
              <button
                key={`${sym.qualified_name}:${sym.range.start}`}
                type="button"
                aria-pressed={active}
                onClick={() => setSelectedSymbol(sym)}
                className={`w-full text-left px-2.5 py-2 flex flex-col gap-1 cursor-pointer border-0 transition-colors ${
                  active
                    ? "bg-[var(--bg-active)]"
                    : "bg-transparent hover:bg-[var(--bg-hover)]"
                }`}
              >
                <div className="flex items-center justify-between gap-2 min-w-0">
                  <div className="flex items-center gap-1.5 min-w-0">
                    <Badge tone={kindMeta.tone} mono>
                      {kindMeta.short}
                    </Badge>
                    <span className="font-mono-tabular text-[12px] font-medium text-[var(--text-primary)] truncate">
                      {sym.qualified_name}
                    </span>
                  </div>
                  <div className="flex items-center gap-1.5 shrink-0 font-mono-tabular text-[10.5px] text-[var(--text-muted)]">
                    {sym.visibility !== "private" ? (
                      <span className="text-[var(--accent-emerald)]">
                        {sym.visibility === "public" ? "pub" : "crate"}
                      </span>
                    ) : null}
                    <span>
                      L{sym.range.start}–{sym.range.end}
                    </span>
                    <span className="text-[var(--text-secondary)]">({lineSpan}L)</span>
                  </div>
                </div>
                <div className="font-mono-tabular text-[11px] text-[var(--text-secondary)] truncate">
                  {sym.signature}
                </div>
              </button>
            );
          })
        )}
      </div>

      {/* Exact Symbol Slice Viewer */}
      <div className="flex-1 min-h-[160px] flex flex-col min-w-0">
        {sliceError ? (
          <div className="rounded-[6px] border border-[var(--accent-coral-border)] bg-[var(--accent-coral-soft)] px-2.5 py-2 text-[12px] text-[var(--accent-coral)]">
            {sliceError}
          </div>
        ) : slice ? (
          <CodeBlock
            title={`${slice.path} :: ${slice.symbol.qualified_name}`}
            subtitle={`L${slice.symbol.range.start}–${slice.symbol.range.end}`}
            content={slice.code}
            language={LANGUAGE_META[slice.language].label}
            showLineNumbers={false}
          />
        ) : (
          <div className="flex-1 flex flex-col items-center justify-center gap-2 rounded-[8px] border border-dashed border-[var(--border-subtle)] bg-[var(--bg-canvas)] p-4 text-center">
            <Code2 size={18} className="text-[var(--text-muted)]" />
            <div className="text-[12px] text-[var(--text-secondary)]">
              Select a symbol above to view &amp; copy its exact line-numbered slice.
            </div>
            {selectedFile ? (
              <CopyTrigger
                text={selectedFile}
                size="sm"
                variant="ghost"
                label="Copy File Path"
                copiedLabel="Path Copied"
              />
            ) : null}
          </div>
        )}
      </div>
    </div>
  );
}
