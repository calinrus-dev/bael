import { Bot, CheckCircle2, Terminal, Wrench } from "lucide-react";
import type { AgentIntegrationInfo } from "../../lib/types";
import { Badge } from "../../ui/atoms/Badge";
import { CopyTrigger } from "../../ui/atoms/CopyTrigger";
import { StatusDot } from "../../ui/atoms/StatusDot";
import { BentoCard } from "../../ui/molecules/BentoCard";
import { CodeBlock } from "../../ui/molecules/CodeBlock";

export interface AgentsViewProps {
  agentInfo: AgentIntegrationInfo | null;
}

export function AgentsView({ agentInfo }: AgentsViewProps) {
  if (!agentInfo) {
    return (
      <div className="p-4 text-[13px] text-[var(--text-secondary)]">
        Loading MCP & agent integration status...
      </div>
    );
  }

  return (
    <div className="flex flex-col h-full min-h-0 gap-3 overflow-y-auto bael-scroll pr-0.5 pb-2">
      {/* Header Summary Bento */}
      <BentoCard
        title="Native MCP Stdio Server & CLI Parity"
        subtitle={`Transport: JSON-RPC 2.0 stdio · Binary: ${agentInfo.binary_hint} · Registry: ${agentInfo.registry_path}`}
        icon={<Bot size={14} />}
        actions={
          <CopyTrigger
            text="bael agent install --target all"
            variant="primary"
            size="sm"
            label="Copy Install All"
            copiedLabel="Command Copied"
          />
        }
        className="shrink-0"
      >
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex flex-wrap items-center gap-2">
            <Badge tone="emerald">
              <CheckCircle2 size={11} />
              {agentInfo.tools.length} Live MCP Tools
            </Badge>
            <Badge tone="cyan" mono>
              bael mcp
            </Badge>
            <Badge tone="neutral" mono>
              bael agent doctor
            </Badge>
          </div>
          <span className="font-mono-tabular text-[11px] text-[var(--text-muted)]">
            Schemas generated directly from Rust structs (`schemars`)
          </span>
        </div>
      </BentoCard>

      {/* Three First-Class Agent Adapters */}
      <div className="grid grid-cols-1 xl:grid-cols-3 gap-3 shrink-0">
        {agentInfo.adapters.map((adapter) => (
          <BentoCard
            key={adapter.id}
            title={adapter.label}
            subtitle={adapter.config_path_hint}
            icon={<Terminal size={14} />}
            actions={
              <StatusDot
                tone={adapter.installed ? "emerald" : "amber"}
                label={adapter.installed ? "Installed" : "Ready"}
              />
            }
            bodyClassName="flex flex-col gap-2.5"
          >
            <div className="flex items-center justify-between gap-2 rounded-[6px] bg-[var(--bg-panel)] border border-[var(--border-subtle)] px-2.5 py-1.5">
              <code className="font-mono-tabular text-[11px] text-[var(--accent-emerald)] truncate">
                {adapter.install_command}
              </code>
              <CopyTrigger
                text={adapter.install_command}
                size="sm"
                variant="ghost"
                label="Copy"
                copiedLabel="Copied"
              />
            </div>

            <CodeBlock
              title={adapter.config_path_hint}
              content={adapter.mcp_snippet}
              language={adapter.config_format}
              maxHeightClass="max-h-60"
            />

            <div className="font-mono-tabular text-[10px] text-[var(--text-muted)] truncate">
              Skill path: {adapter.adapter_path}
            </div>
          </BentoCard>
        ))}
      </div>

      {/* Live Tool Catalog */}
      <BentoCard
        title="Live MCP Tool Catalog"
        subtitle="Exposed over `bael mcp` stdio with deterministic token-bounded responses"
        icon={<Wrench size={14} />}
        className="shrink-0"
      >
        <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
          {agentInfo.tools.map((tool) => (
            <div
              key={tool.name}
              className="flex flex-col gap-1.5 rounded-[8px] bg-[var(--bg-panel)] border border-[var(--border-subtle)] p-3"
            >
              <div className="flex items-center justify-between gap-2">
                <span className="font-mono-tabular text-[13px] font-semibold text-[var(--accent-cyan)]">
                  {tool.name}
                </span>
                <Badge tone="emerald" mono>
                  active
                </Badge>
              </div>
              <p className="m-0 text-[12px] text-[var(--text-secondary)] leading-relaxed">
                {tool.description}
              </p>
            </div>
          ))}
        </div>
      </BentoCard>
    </div>
  );
}
