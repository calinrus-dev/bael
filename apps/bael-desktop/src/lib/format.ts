import type { AuditSeverity, FileRole, Language, MemoryKind, SymbolKind } from "./types";

export function formatNumber(n: number): string {
  return n.toLocaleString("en-US");
}

export function formatCompact(n: number): string {
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
  if (n >= 10_000) return `${(n / 1_000).toFixed(1)}k`;
  if (n >= 1_000) return `${(n / 1_000).toFixed(2)}k`;
  return String(n);
}

export function formatBytes(bytes: number): string {
  if (bytes >= 1_048_576) return `${(bytes / 1_048_576).toFixed(1)} MiB`;
  if (bytes >= 1_024) return `${(bytes / 1_024).toFixed(1)} KiB`;
  return `${bytes} B`;
}

export const ROLE_META: Record<
  FileRole,
  { label: string; color: string; badgeTone: "emerald" | "cyan" | "amber" | "coral" | "neutral" | "violet" }
> = {
  code: { label: "Code", color: "#10b981", badgeTone: "emerald" },
  shader: { label: "Shader", color: "#38bdf8", badgeTone: "cyan" },
  test: { label: "Test", color: "#a78bfa", badgeTone: "violet" },
  doc: { label: "Doc", color: "#f59e0b", badgeTone: "amber" },
  script: { label: "Script", color: "#fb7185", badgeTone: "coral" },
  config: { label: "Config", color: "#94a3b8", badgeTone: "neutral" },
  asset: { label: "Asset", color: "#64748b", badgeTone: "neutral" },
};

export const LANGUAGE_META: Record<Language, { label: string; color: string; short: string }> = {
  mojo: { label: "Mojo", color: "#f97316", short: "MOJO" },
  rust: { label: "Rust", color: "#fb923c", short: "RS" },
  c: { label: "C", color: "#38bdf8", short: "C" },
  cpp: { label: "C++", color: "#60a5fa", short: "C++" },
  slang: { label: "Slang", color: "#22d3ee", short: "SLANG" },
  glsl: { label: "GLSL", color: "#06b6d4", short: "GLSL" },
  hlsl: { label: "HLSL", color: "#0ea5e9", short: "HLSL" },
  wgsl: { label: "WGSL", color: "#14b8a6", short: "WGSL" },
  python: { label: "Python", color: "#facc15", short: "PY" },
  typescript: { label: "TypeScript", color: "#3b82f6", short: "TS" },
  javascript: { label: "JavaScript", color: "#eab308", short: "JS" },
  markdown: { label: "Markdown", color: "#a78bfa", short: "MD" },
  toml: { label: "TOML", color: "#10b981", short: "TOML" },
  json: { label: "JSON", color: "#34d399", short: "JSON" },
  yaml: { label: "YAML", color: "#c084fc", short: "YAML" },
  shell: { label: "Shell", color: "#4ade80", short: "SH" },
  cmake: { label: "CMake", color: "#f43f5e", short: "CMAKE" },
  other: { label: "Other", color: "#64748b", short: "TXT" },
};

export const FILTERABLE_ROLES: FileRole[] = [
  "code",
  "shader",
  "test",
  "doc",
  "script",
  "config",
];

export const SYMBOL_KIND_META: Record<
  SymbolKind,
  { short: string; label: string; tone: "emerald" | "cyan" | "amber" | "coral" | "violet" | "neutral" }
> = {
  function: { short: "fn", label: "Function", tone: "emerald" },
  method: { short: "method", label: "Method", tone: "emerald" },
  struct: { short: "struct", label: "Struct", tone: "cyan" },
  class: { short: "class", label: "Class", tone: "cyan" },
  enum: { short: "enum", label: "Enum", tone: "amber" },
  union: { short: "union", label: "Union", tone: "amber" },
  trait: { short: "trait", label: "Trait", tone: "violet" },
  interface: { short: "iface", label: "Interface", tone: "violet" },
  type_alias: { short: "type", label: "Type Alias", tone: "cyan" },
  constant: { short: "const", label: "Constant", tone: "amber" },
  module: { short: "mod", label: "Module", tone: "neutral" },
  namespace: { short: "ns", label: "Namespace", tone: "neutral" },
  shader_entry: { short: "shader", label: "Shader Entry", tone: "coral" },
  c_buffer: { short: "cbuffer", label: "CBuffer", tone: "cyan" },
  parameter_block: { short: "pblock", label: "Param Block", tone: "cyan" },
  macro: { short: "macro", label: "Macro", tone: "amber" },
  heading: { short: "h", label: "Heading", tone: "neutral" },
};

export const SEVERITY_META: Record<
  AuditSeverity,
  { label: string; tone: "coral" | "amber" | "cyan" }
> = {
  error: { label: "Error", tone: "coral" },
  warning: { label: "Warning", tone: "amber" },
  info: { label: "Info", tone: "cyan" },
};

export const MEMORY_KIND_META: Record<
  MemoryKind,
  { label: string; tone: "emerald" | "cyan" | "coral" | "amber" }
> = {
  decision: { label: "Decision", tone: "emerald" },
  invariant: { label: "Invariant", tone: "cyan" },
  pitfall: { label: "Pitfall", tone: "coral" },
  note: { label: "Note", tone: "amber" },
};

export function formatShortTimestamp(iso: string): string {
  const parsed = Date.parse(iso);
  if (Number.isNaN(parsed)) return iso;
  const diffSec = Math.round((Date.now() - parsed) / 1000);
  if (diffSec < 60 && diffSec >= -60) return "just now";
  const absMin = Math.round(Math.abs(diffSec) / 60);
  if (absMin < 60) return diffSec >= 0 ? `${absMin}m ago` : `in ${absMin}m`;
  const absHr = Math.round(absMin / 60);
  if (absHr < 48) return diffSec >= 0 ? `${absHr}h ago` : `in ${absHr}h`;
  const absDays = Math.round(absHr / 24);
  if (absDays < 30) return diffSec >= 0 ? `${absDays}d ago` : `in ${absDays}d`;
  return iso.slice(0, 10);
}
