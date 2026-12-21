import { useEffect, useMemo, useRef, useState } from "react";
import { ArrowRight, Command, Search } from "lucide-react";
import { Badge } from "../atoms/Badge";
import { Kbd } from "../atoms/Kbd";

export interface PaletteAction {
  id: string;
  group: "Navigation" | "Project" | "Preset" | "Action";
  label: string;
  detail?: string;
  onSelect: () => void;
}

export interface CommandPaletteProps {
  open: boolean;
  onClose: () => void;
  actions: PaletteAction[];
}

export function CommandPalette({ open, onClose, actions }: CommandPaletteProps) {
  const dialogRef = useRef<HTMLDialogElement | null>(null);
  const inputRef = useRef<HTMLInputElement | null>(null);
  const [query, setQuery] = useState("");
  const [activeIndex, setActiveIndex] = useState(0);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return actions;
    return actions.filter((item) => {
      const hay = `${item.group} ${item.label} ${item.detail ?? ""}`.toLowerCase();
      return hay.includes(q);
    });
  }, [actions, query]);

  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;

    if (open) {
      setQuery("");
      setActiveIndex(0);
      if (!dialog.open) {
        dialog.showModal();
      }
      window.setTimeout(() => inputRef.current?.focus(), 10);
    } else if (dialog.open) {
      dialog.close();
    }
  }, [open]);

  // Light-dismiss pointer outside fallback for engines without native `closedby="any"` (WebKitGTK).
  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;

    const isOutside = (e: PointerEvent) => {
      const rect = dialog.getBoundingClientRect();
      return (
        e.clientX < rect.left ||
        e.clientX > rect.right ||
        e.clientY < rect.top ||
        e.clientY > rect.bottom
      );
    };

    let pressedOutside = false;
    const onPointerDown = (e: PointerEvent) => {
      pressedOutside = isOutside(e);
    };
    const onPointerUp = (e: PointerEvent) => {
      if (pressedOutside && isOutside(e)) {
        onClose();
      }
      pressedOutside = false;
    };
    const onCloseEvent = () => {
      dialog.returnValue = "";
      onClose();
    };

    dialog.addEventListener("pointerdown", onPointerDown);
    dialog.addEventListener("pointerup", onPointerUp);
    dialog.addEventListener("close", onCloseEvent);
    return () => {
      dialog.removeEventListener("pointerdown", onPointerDown);
      dialog.removeEventListener("pointerup", onPointerUp);
      dialog.removeEventListener("close", onCloseEvent);
    };
  }, [onClose]);

  const clampedIndex = Math.min(activeIndex, Math.max(0, filtered.length - 1));

  function handleSelect(item: PaletteAction) {
    onClose();
    item.onSelect();
  }

  return (
    <dialog
      ref={dialogRef}
      aria-labelledby="bael-palette-title"
      className="bael-dialog"
      {...({ closedby: "any" } as Record<string, string>)}
    >
      <h1 id="bael-palette-title" className="sr-only">
        Bael Command Palette
      </h1>
      <div className="flex items-center gap-2.5 px-3.5 py-2.5 border-b border-[var(--border-subtle)] bg-[var(--bg-card)]">
        <Search size={15} className="text-[var(--accent-cyan)] shrink-0" />
        <input
          ref={inputRef}
          type="text"
          value={query}
          onChange={(e) => {
            setQuery(e.target.value);
            setActiveIndex(0);
          }}
          onKeyDown={(e) => {
            if (e.key === "ArrowDown") {
              e.preventDefault();
              setActiveIndex((prev) => Math.min(filtered.length - 1, prev + 1));
            } else if (e.key === "ArrowUp") {
              e.preventDefault();
              setActiveIndex((prev) => Math.max(0, prev - 1));
            } else if (e.key === "Enter" && filtered[clampedIndex]) {
              e.preventDefault();
              handleSelect(filtered[clampedIndex]);
            }
          }}
          placeholder="Search projects, views, presets, or actions..."
          className="flex-1 bg-transparent text-[13px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
        />
        <Kbd>Esc</Kbd>
      </div>

      <div className="flex-1 min-h-0 overflow-y-auto bael-scroll p-2">
        {filtered.length === 0 ? (
          <div className="py-10 text-center text-[12px] text-[var(--text-muted)]">
            No matching commands for “{query}”.
          </div>
        ) : (
          <ul className="m-0 p-0 list-none flex flex-col gap-0.5" role="listbox">
            {filtered.map((item, idx) => {
              const selected = idx === clampedIndex;
              return (
                <li key={item.id} role="option" aria-selected={selected}>
                  <button
                    type="button"
                    onMouseEnter={() => setActiveIndex(idx)}
                    onClick={() => handleSelect(item)}
                    className={`w-full flex items-center justify-between gap-3 px-2.5 py-2 rounded-[6px] text-left cursor-pointer border transition-colors ${
                      selected
                        ? "bg-[var(--bg-active)] border-[var(--border-hover)] text-[var(--text-primary)]"
                        : "bg-transparent border-transparent text-[var(--text-secondary)] hover:bg-[var(--bg-hover)]"
                    }`}
                  >
                    <div className="flex items-center gap-2.5 min-w-0">
                      <Badge
                        tone={
                          item.group === "Project"
                            ? "emerald"
                            : item.group === "Preset"
                              ? "cyan"
                              : item.group === "Action"
                                ? "amber"
                                : "neutral"
                        }
                      >
                        {item.group}
                      </Badge>
                      <span className="text-[13px] font-medium truncate">{item.label}</span>
                      {item.detail ? (
                        <span className="font-mono-tabular text-[11px] text-[var(--text-muted)] truncate">
                          {item.detail}
                        </span>
                      ) : null}
                    </div>
                    <ArrowRight
                      size={13}
                      className={selected ? "text-[var(--accent-emerald)] shrink-0" : "opacity-0 shrink-0"}
                    />
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </div>

      <div className="flex items-center justify-between px-3.5 py-2 border-t border-[var(--border-subtle)] bg-[var(--bg-canvas)] text-[11px] text-[var(--text-muted)]">
        <span className="inline-flex items-center gap-1.5">
          <Command size={12} />
          <span>Navigate with ↑ ↓ and Enter</span>
        </span>
        <span className="font-mono-tabular">{filtered.length} commands</span>
      </div>
    </dialog>
  );
}
