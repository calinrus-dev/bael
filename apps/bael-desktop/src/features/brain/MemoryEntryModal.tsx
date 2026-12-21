import { useEffect, useId, useRef, useState } from "react";
import { Plus, X } from "lucide-react";
import { MEMORY_KIND_META } from "../../lib/format";
import type { MemoryKind, NewMemoryEntryArgs } from "../../lib/types";
import { Button } from "../../ui/atoms/Button";
import { IconButton } from "../../ui/atoms/IconButton";

export interface MemoryEntryModalProps {
  open: boolean;
  onClose: () => void;
  onSubmit: (args: NewMemoryEntryArgs) => Promise<void>;
}

const MEMORY_KINDS: MemoryKind[] = ["decision", "invariant", "pitfall", "note"];

export function MemoryEntryModal({ open, onClose, onSubmit }: MemoryEntryModalProps) {
  const dialogRef = useRef<HTMLDialogElement | null>(null);
  const titleInputRef = useRef<HTMLInputElement | null>(null);
  const titleId = useId();

  const [title, setTitle] = useState("");
  const [kind, setKind] = useState<MemoryKind>("decision");
  const [author, setAuthor] = useState("");
  const [tagsText, setTagsText] = useState("");
  const [pathsText, setPathsText] = useState("");
  const [body, setBody] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;

    if (open) {
      setError(null);
      if (!dialog.open) {
        dialog.showModal();
      }
      window.setTimeout(() => titleInputRef.current?.focus(), 10);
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

  async function handleFormSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError(null);

    const cleanTitle = title.trim();
    const cleanBody = body.trim();
    if (!cleanTitle) {
      setError("Title is required.");
      return;
    }
    if (!cleanBody) {
      setError("Markdown body is required.");
      return;
    }

    const tags = tagsText
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);
    const paths = pathsText
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);

    setSubmitting(true);
    try {
      await onSubmit({
        title: cleanTitle,
        kind,
        tags,
        paths,
        author: author.trim() || null,
        body: cleanBody,
      });
      setTitle("");
      setKind("decision");
      setAuthor("");
      setTagsText("");
      setPathsText("");
      setBody("");
      onClose();
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <dialog
      ref={dialogRef}
      aria-labelledby={titleId}
      className="bael-dialog bael-dialog-form"
      {...({ closedby: "any" } as Record<string, string>)}
    >
      <div className="flex items-center justify-between gap-2 px-4 py-3 border-b border-[var(--border-subtle)] bg-[var(--bg-card)] shrink-0">
        <h1 id={titleId} className="m-0 text-[14px] font-semibold text-[var(--text-primary)]">
          New Shared Memory Entry
        </h1>
        <IconButton label="Close modal" size="sm" onClick={onClose}>
          <X size={15} />
        </IconButton>
      </div>

      <form
        onSubmit={(e) => void handleFormSubmit(e)}
        className="flex-1 min-h-0 overflow-y-auto bael-scroll p-4 flex flex-col gap-3"
      >
        {error ? (
          <div className="rounded-[6px] border border-[var(--accent-coral-border)] bg-[var(--accent-coral-soft)] px-3 py-2 text-[12px] text-[#fda4af]">
            {error}
          </div>
        ) : null}

        <div className="flex flex-col gap-1">
          <label
            htmlFor="bael-mem-title"
            className="text-[11px] font-semibold uppercase tracking-[0.06em] text-[var(--text-secondary)]"
          >
            Title
          </label>
          <input
            ref={titleInputRef}
            id="bael-mem-title"
            type="text"
            required
            autoFocus
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder="e.g. Never link OpenSSL or libgit2 in bael-git"
            className="h-8 px-2.5 rounded-[6px] bg-[var(--bg-canvas)] border border-[var(--border-subtle)] text-[13px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:border-[var(--accent-cyan)] focus:outline-none"
          />
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <fieldset className="m-0 p-0 border-0 flex flex-col gap-1">
            <legend className="text-[11px] font-semibold uppercase tracking-[0.06em] text-[var(--text-secondary)] mb-1">
              Kind
            </legend>
            <div className="grid grid-cols-2 gap-1.5">
              {MEMORY_KINDS.map((k) => {
                const active = kind === k;
                const meta = MEMORY_KIND_META[k];
                return (
                  <button
                    key={k}
                    type="button"
                    aria-pressed={active}
                    onClick={() => setKind(k)}
                    className={`h-7 px-2 rounded-[6px] border text-[12px] font-medium cursor-pointer transition-colors ${
                      active
                        ? "bg-[var(--bg-active)] text-[var(--text-primary)] border-[var(--accent-cyan)]"
                        : "bg-[var(--bg-canvas)] text-[var(--text-secondary)] border-[var(--border-subtle)] hover:bg-[var(--bg-hover)]"
                    }`}
                  >
                    {meta.label}
                  </button>
                );
              })}
            </div>
          </fieldset>

          <div className="flex flex-col gap-1">
            <label
              htmlFor="bael-mem-author"
              className="text-[11px] font-semibold uppercase tracking-[0.06em] text-[var(--text-secondary)]"
            >
              Author (optional)
            </label>
            <input
              id="bael-mem-author"
              type="text"
              value={author}
              onChange={(e) => setAuthor(e.target.value)}
              placeholder="e.g. Elena / agent-architect"
              className="h-8 px-2.5 rounded-[6px] bg-[var(--bg-canvas)] border border-[var(--border-subtle)] text-[13px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:border-[var(--accent-cyan)] focus:outline-none"
            />
          </div>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <div className="flex flex-col gap-1">
            <label
              htmlFor="bael-mem-tags"
              className="text-[11px] font-semibold uppercase tracking-[0.06em] text-[var(--text-secondary)]"
            >
              Tags (comma-separated)
            </label>
            <input
              id="bael-mem-tags"
              type="text"
              value={tagsText}
              onChange={(e) => setTagsText(e.target.value)}
              placeholder="architecture, rust, shaders"
              className="h-8 px-2.5 rounded-[6px] bg-[var(--bg-canvas)] border border-[var(--border-subtle)] font-mono-tabular text-[12px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:border-[var(--accent-cyan)] focus:outline-none"
            />
          </div>

          <div className="flex flex-col gap-1">
            <label
              htmlFor="bael-mem-paths"
              className="text-[11px] font-semibold uppercase tracking-[0.06em] text-[var(--text-secondary)]"
            >
              Related Paths (comma-separated)
            </label>
            <input
              id="bael-mem-paths"
              type="text"
              value={pathsText}
              onChange={(e) => setPathsText(e.target.value)}
              placeholder="src/sim.rs, shaders/pbr.slang"
              className="h-8 px-2.5 rounded-[6px] bg-[var(--bg-canvas)] border border-[var(--border-subtle)] font-mono-tabular text-[12px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:border-[var(--accent-cyan)] focus:outline-none"
            />
          </div>
        </div>

        <div className="flex flex-col gap-1">
          <label
            htmlFor="bael-mem-body"
            className="text-[11px] font-semibold uppercase tracking-[0.06em] text-[var(--text-secondary)]"
          >
            Markdown Body
          </label>
          <textarea
            id="bael-mem-body"
            required
            rows={6}
            value={body}
            onChange={(e) => setBody(e.target.value)}
            placeholder="Document the decision rationale, invariant constraint, or pitfall workaround..."
            className="p-2.5 rounded-[6px] bg-[var(--bg-canvas)] border border-[var(--border-subtle)] font-mono-tabular text-[12px] leading-relaxed text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:border-[var(--accent-cyan)] focus:outline-none resize-y"
          />
        </div>

        <div className="flex items-center justify-end gap-2 pt-2 border-t border-[var(--border-subtle)]">
          <Button variant="ghost" size="sm" onClick={onClose} disabled={submitting}>
            Cancel
          </Button>
          <Button
            type="submit"
            variant="primary"
            size="sm"
            disabled={submitting}
            icon={<Plus size={13} />}
          >
            {submitting ? "Saving..." : "Save to .bael/memory/"}
          </Button>
        </div>
      </form>
    </dialog>
  );
}
