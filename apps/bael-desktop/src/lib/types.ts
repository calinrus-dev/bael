// Exact 1:1 TypeScript mirror of `crates/bael-model/src/{types,analysis}.rs` and Tauri IPC DTOs.

export type Language =
  | "mojo"
  | "rust"
  | "c"
  | "cpp"
  | "slang"
  | "glsl"
  | "hlsl"
  | "wgsl"
  | "python"
  | "typescript"
  | "javascript"
  | "markdown"
  | "toml"
  | "json"
  | "yaml"
  | "shell"
  | "cmake"
  | "other";

export type FileRole =
  | "code"
  | "shader"
  | "test"
  | "doc"
  | "script"
  | "config"
  | "asset";

export type ExportMode = "full" | "skeleton" | "tree" | "diff";

export type OmitReason = "budget_exceeded" | "binary_or_unreadable";

export interface FileEntry {
  path: string;
  language: Language;
  role: FileRole;
  lines: number;
  bytes: number;
  tokens: number;
}

export interface DirStats {
  path: string;
  file_count: number;
  lines: number;
  bytes: number;
  tokens: number;
  children: DirStats[];
}

export interface DirSummary {
  path: string;
  files: number;
  lines: number;
  tokens: number;
}

export interface LanguageStats {
  language: Language;
  files: number;
  lines: number;
  tokens: number;
  bytes: number;
}

export interface RoleStats {
  role: FileRole;
  files: number;
  lines: number;
  tokens: number;
  bytes: number;
}

export interface Hotspot {
  path: string;
  language: Language;
  role: FileRole;
  lines: number;
  tokens: number;
  exceeds_threshold: boolean;
}

export interface RepoStats {
  root: string;
  total_files: number;
  total_lines: number;
  total_bytes: number;
  total_tokens: number;
  scan_ms: number;
  line_threshold: number;
  by_language: LanguageStats[];
  by_role: RoleStats[];
  hotspots: Hotspot[];
  tree: DirStats;
}

export interface Preset {
  name: string;
  description?: string | null;
  paths: string[];
  globs: string[];
  roles: FileRole[];
  mode: ExportMode;
  budget?: number | null;
  include_toc: boolean;
}

export interface BaelConfig {
  line_threshold: number;
  presets: Preset[];
}

export interface ProjectOverview {
  name: string;
  root: string;
  branch: string | null;
  is_dirty: boolean | null;
  total_files: number;
  total_lines: number;
  total_tokens: number;
  scan_ms: number;
  top_languages: LanguageStats[];
  by_role: RoleStats[];
  top_dirs: DirSummary[];
  presets: string[];
  hotspots: Hotspot[];
}

export interface PackedFileInfo {
  path: string;
  language: Language;
  role: FileRole;
  lines: number;
  tokens: number;
}

export interface OmittedFile {
  path: string;
  tokens: number;
  reason: OmitReason;
}

export interface PackOutput {
  mode: ExportMode;
  markdown: string;
  included_files: PackedFileInfo[];
  omitted_files: OmittedFile[];
  total_files: number;
  total_lines: number;
  total_tokens: number;
  truncated: boolean;
}

export interface ProjectRecord {
  name: string;
  path: string;
}

export interface ProjectCardData {
  record: ProjectRecord;
  exists: boolean;
  overview: ProjectOverview | null;
}

export interface WorkspaceSnapshot {
  overview: ProjectOverview;
  stats: RepoStats;
  files: FileEntry[];
  config: BaelConfig;
}

export interface PackCommandArgs {
  root: string;
  paths: string[];
  globs: string[];
  roles: FileRole[];
  preset: string | null;
  mode: ExportMode;
  budget: number | null;
  include_toc: boolean;
  diff_base: string | null;
  max_depth: number | null;
}

export interface ToolDefinition {
  name: string;
  description: string;
  inputSchema: Record<string, unknown>;
}

export interface AgentAdapterStatus {
  id: string;
  label: string;
  installed: boolean;
  adapter_path: string;
  install_command: string;
  config_path_hint: string;
  config_format: string;
  mcp_snippet: string;
}

export interface AgentIntegrationInfo {
  binary_hint: string;
  registry_path: string;
  adapters: AgentAdapterStatus[];
  tools: ToolDefinition[];
}

// ============================================================================
// Phase 2: AST Outline, Symbol Slice, Dependency Graph, Blast Radius, Audit
// ============================================================================

export type SymbolKind =
  | "function"
  | "method"
  | "struct"
  | "class"
  | "enum"
  | "union"
  | "trait"
  | "interface"
  | "type_alias"
  | "constant"
  | "module"
  | "namespace"
  | "shader_entry"
  | "c_buffer"
  | "parameter_block"
  | "macro"
  | "heading";

export type Visibility = "public" | "crate" | "private";

export interface LineRange {
  start: number;
  end: number;
}

export interface SymbolItem {
  name: string;
  qualified_name: string;
  kind: SymbolKind;
  signature: string;
  range: LineRange;
  visibility: Visibility;
}

export interface FileOutline {
  path: string;
  language: Language;
  total_lines: number;
  symbols: SymbolItem[];
}

export interface SymbolSlice {
  path: string;
  language: Language;
  symbol: SymbolItem;
  code: string;
}

export interface GraphEdge {
  from: string;
  to: string;
  line: number;
  specifier: string;
}

export interface GraphNode {
  path: string;
  language: Language;
  role: FileRole;
  in_degree: number;
  out_degree: number;
}

export interface DependencyGraph {
  root: string;
  nodes: GraphNode[];
  edges: GraphEdge[];
  cycles: string[][];
  orphans: string[];
}

export interface ImpactNode {
  path: string;
  depth: number;
  role: FileRole;
  is_test: boolean;
}

export interface ImpactReport {
  target: string;
  max_depth: number | null;
  direct_dependents: string[];
  transitive_dependents: string[];
  affected_tests: string[];
  nodes: ImpactNode[];
  total_affected: number;
}

export type AuditSeverity = "error" | "warning" | "info";

export interface AuditFinding {
  severity: AuditSeverity;
  rule: string;
  path: string | null;
  line: number | null;
  symbol: string | null;
  message: string;
}

export interface AuditSummary {
  total: number;
  errors: number;
  warnings: number;
  info: number;
  files_scanned: number;
  cycles_found: number;
}

export interface AuditReport {
  root: string;
  rules_source: string;
  summary: AuditSummary;
  findings: AuditFinding[];
}

export type NavViewId =
  | "projects"
  | "exporter"
  | "graph"
  | "analytics"
  | "audit"
  | "agents"
  | "git"
  | "brain";
