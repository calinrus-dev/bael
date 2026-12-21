use std::path::PathBuf;

use bael_model::{ExportMode, FileRole, MemoryId, MemoryKind, PresetName, TokenBudget};
use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(
    name = "bael",
    version,
    about = "Cross-platform engineering workbench, Markdown context packer, and native MCP server"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Print a compact repository overview (~400 tokens)
    Overview(OverviewCmd),
    /// Render a deterministic Unicode repository tree
    Tree(TreeCmd),
    /// Show detailed language, role, directory, and hotspot statistics
    Stats(StatsCmd),
    /// Export repository files, AST skeleton, tree, or git diff as deterministic Markdown
    Pack(PackCmd),
    /// Extract a structural symbol outline for a source file
    Outline(OutlineCmd),
    /// Slice exact line-numbered source code for a named symbol
    Slice(SliceCmd),
    /// Inspect intra-repository dependency graph, cycles, and orphans
    Graph(GraphCmd),
    /// Compute reverse-dependency blast radius for a target file
    Impact(ImpactCmd),
    /// Run engineering quality audit (file length, function size, cycles, layers, markers)
    Audit(AuditCmd),
    /// Inspect Git working tree status and commit timeline
    Git(GitCmd),
    /// Inspect GitHub PRs, issues, and Actions workflow runs via `gh`
    Gh(GhCmd),
    /// Surgically extract compiler, test, and lint failures from a failed CI run
    CiErrors(CiErrorsCmd),
    /// Manage shared repository agent memory (.bael/memory/)
    Memory(MemoryCmd),
    /// Discover or read project Markdown documentation (README, ROADMAP, docs/*.md)
    Docs(DocsCmd),
    /// Manage tracked local repositories
    Projects(ProjectsCmd),
    /// Start the native JSON-RPC 2.0 stdio MCP server
    Mcp,
    /// Install or verify AI agent adapters (Antigravity, Codex, Claude Code)
    Agent(AgentCmd),
}

#[derive(Debug, Args)]
pub struct OverviewCmd {
    /// Repository root directory (defaults to current directory)
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Output machine-readable JSON
    #[arg(long, conflicts_with = "md")]
    pub json: bool,
    /// Output compact Markdown digest
    #[arg(long, conflicts_with = "json")]
    pub md: bool,
    /// Number of hotspot files to list
    #[arg(long, default_value_t = 5)]
    pub top: usize,
    /// Line count threshold for flagging hotspots
    #[arg(long)]
    pub threshold: Option<usize>,
}

#[derive(Debug, Args)]
pub struct TreeCmd {
    /// Repository root directory (defaults to current directory)
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Maximum directory depth to render
    #[arg(long)]
    pub depth: Option<usize>,
    /// Filter by file roles (comma-separated or repeatable: code,shader,test,doc,script,config,asset)
    #[arg(long, value_delimiter = ',')]
    pub roles: Vec<FileRole>,
    /// Copy rendered tree to OS clipboard
    #[arg(long)]
    pub copy: bool,
    /// Output structured JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct StatsCmd {
    /// Repository root directory (defaults to current directory)
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Number of largest hotspot files to show
    #[arg(long, default_value_t = 15)]
    pub top: usize,
    /// Line count threshold for flagging oversized files
    #[arg(long)]
    pub threshold: Option<usize>,
    /// Output structured JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct PackCmd {
    /// Repository root directory (defaults to current directory)
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Repository-relative file or directory paths to include (comma-separated or repeatable)
    #[arg(long, value_delimiter = ',')]
    pub paths: Vec<String>,
    /// Glob patterns to include (comma-separated or repeatable)
    #[arg(long, value_delimiter = ',')]
    pub globs: Vec<String>,
    /// Filter by file roles (comma-separated or repeatable)
    #[arg(long, value_delimiter = ',')]
    pub roles: Vec<FileRole>,
    /// Named preset from .bael/config.toml
    #[arg(long)]
    pub preset: Option<PresetName>,
    /// Export mode: full, skeleton, tree, or diff
    #[arg(long, default_value = "full")]
    pub mode: ExportMode,
    /// Base git ref for diff mode (defaults to working-tree diff)
    #[arg(long)]
    pub diff_base: Option<String>,
    /// Positive token budget (e.g. 16000, 32k, 128K)
    #[arg(long)]
    pub budget: Option<TokenBudget>,
    /// Include a Markdown table of contents
    #[arg(long)]
    pub toc: bool,
    /// Copy output Markdown to OS clipboard
    #[arg(long)]
    pub copy: bool,
    /// Write output Markdown to a file
    #[arg(short = 'o', long = "output")]
    pub output: Option<PathBuf>,
    /// Output structured JSON instead of raw Markdown
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct OutlineCmd {
    /// Repository root directory
    pub path: PathBuf,
    /// Repository-relative file path to outline
    pub file: String,
    /// Output structured JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct SliceCmd {
    /// Repository root directory
    pub path: PathBuf,
    /// Repository-relative file path containing the symbol
    pub file: String,
    /// Exact or qualified symbol name (e.g. `PhysicsWorld.empty`, `Engine::step`)
    pub symbol: String,
    /// Output structured JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct GraphCmd {
    /// Repository root directory (defaults to current directory)
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Show only dependency cycles
    #[arg(long)]
    pub cycles_only: bool,
    /// Show only orphan modules
    #[arg(long)]
    pub orphans_only: bool,
    /// Maximum number of edges/orphans/cycles to print
    #[arg(long, default_value_t = 100)]
    pub limit: usize,
    /// Output structured JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct ImpactCmd {
    /// Repository root directory
    pub path: PathBuf,
    /// Repository-relative target file path
    pub target: String,
    /// Maximum reverse-dependency hop depth
    #[arg(long)]
    pub max_depth: Option<usize>,
    /// Output structured JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct AuditCmd {
    /// Repository root directory (defaults to current directory)
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Optional path to a custom rules TOML file (defaults to .bael/rules.toml)
    #[arg(long)]
    pub rules: Option<PathBuf>,
    /// Maximum number of findings to display
    #[arg(long, default_value_t = 100)]
    pub limit: usize,
    /// Output structured JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct GitCmd {
    #[command(subcommand)]
    pub action: GitAction,
}

#[derive(Debug, Subcommand)]
pub enum GitAction {
    /// Show Git branch, HEAD SHA, ahead/behind, staged/modified/untracked files, and remote
    Status {
        /// Repository root directory (defaults to current directory)
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Output structured JSON
        #[arg(long)]
        json: bool,
    },
    /// Show recent commit history
    Timeline {
        /// Repository root directory (defaults to current directory)
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Maximum number of commits to show
        #[arg(long, default_value_t = 20)]
        limit: usize,
        /// Output structured JSON
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Args)]
pub struct GhCmd {
    #[command(subcommand)]
    pub action: GhAction,
}

#[derive(Debug, Subcommand)]
pub enum GhAction {
    /// Show open PRs, open issues, and recent GitHub Actions runs
    Status {
        /// Repository root directory (defaults to current directory)
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Maximum entries per section (PRs, issues, CI runs)
        #[arg(long, default_value_t = 10)]
        limit: usize,
        /// Output structured JSON
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Args)]
pub struct CiErrorsCmd {
    /// Repository root directory (defaults to current directory)
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Pull request number whose latest failed run to inspect
    #[arg(long, conflicts_with = "run")]
    pub pr: Option<u64>,
    /// Explicit GitHub Actions run ID to inspect
    #[arg(long, conflicts_with = "pr")]
    pub run: Option<u64>,
    /// Maximum total failure log lines to extract
    #[arg(long, default_value_t = 120)]
    pub max_lines: usize,
    /// Output structured JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct MemoryCmd {
    #[command(subcommand)]
    pub action: MemoryAction,
}

#[derive(Debug, Subcommand)]
pub enum MemoryAction {
    /// List shared memory entries in .bael/memory/
    List {
        /// Repository root directory (defaults to current directory)
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Filter by kind (decision, invariant, pitfall, note)
        #[arg(long)]
        kind: Option<MemoryKind>,
        /// Filter by tag (case-insensitive)
        #[arg(long)]
        tag: Option<String>,
        /// Output structured JSON
        #[arg(long)]
        json: bool,
    },
    /// Ranked BM25 search across shared memory entries
    Search {
        /// Repository root directory (defaults to current directory)
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Search query text
        #[arg(short = 'q', long, default_value = "")]
        query: String,
        /// Optional kind filter (decision, invariant, pitfall, note)
        #[arg(long)]
        kind: Option<MemoryKind>,
        /// Optional repository-relative paths to boost scoped memories (comma-separated or repeatable)
        #[arg(long, value_delimiter = ',')]
        paths: Vec<String>,
        /// Maximum number of ranked hits to return
        #[arg(long, default_value_t = 10)]
        limit: usize,
        /// Output structured JSON
        #[arg(long)]
        json: bool,
    },
    /// Add a new shared memory entry in .bael/memory/<id>.md
    Add {
        /// Repository root directory (defaults to current directory)
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Concise title for the memory entry
        #[arg(long)]
        title: String,
        /// Classification kind (decision, invariant, pitfall, note)
        #[arg(long, default_value = "note")]
        kind: MemoryKind,
        /// Tags (comma-separated or repeatable)
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
        /// Scoped repository-relative paths (comma-separated or repeatable)
        #[arg(long, value_delimiter = ',')]
        paths: Vec<String>,
        /// Markdown body content
        #[arg(long)]
        body: String,
        /// Optional author or agent name
        #[arg(long)]
        author: Option<String>,
        /// Optional explicit lowercase slug ID ([a-z0-9_-])
        #[arg(long)]
        id: Option<MemoryId>,
        /// Output structured JSON
        #[arg(long)]
        json: bool,
    },
    /// Delete a shared memory entry by ID
    Delete {
        /// Repository root directory (defaults to current directory)
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Memory entry ID to delete
        #[arg(long)]
        id: MemoryId,
        /// Output structured JSON
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Args)]
pub struct DocsCmd {
    /// Repository root directory (defaults to current directory)
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Optional repository-relative doc path to read in full (e.g. README.md or docs/ARCHITECTURE.md)
    #[arg(long)]
    pub read: Option<String>,
    /// Output structured JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct ProjectsCmd {
    #[command(subcommand)]
    pub action: Option<ProjectsAction>,
}

#[derive(Debug, Subcommand)]
pub enum ProjectsAction {
    /// Register a local repository directory
    Add {
        /// Path to the repository
        path: PathBuf,
        /// Optional friendly project name (defaults to directory name)
        #[arg(long)]
        name: Option<String>,
    },
    /// List registered repositories
    List {
        /// Output structured JSON
        #[arg(long)]
        json: bool,
    },
    /// Remove a registered repository by name or path
    Remove {
        /// Project name or path to remove
        target: String,
    },
}

#[derive(Debug, Args)]
pub struct AgentCmd {
    #[command(subcommand)]
    pub action: AgentAction,
}

#[derive(Debug, Subcommand)]
pub enum AgentAction {
    /// Install Bael skills and MCP configuration snippets for supported AI agents
    Install {
        /// Target agent runtime
        #[arg(long, value_enum)]
        target: AgentTarget,
        /// Print planned actions without writing files
        #[arg(long)]
        dry_run: bool,
    },
    /// Verify Bael binary availability and agent adapter installations
    Doctor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum AgentTarget {
    Antigravity,
    Codex,
    Claude,
    All,
}
