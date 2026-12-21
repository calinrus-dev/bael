import { useState } from "react";
import { Check, Copy } from "lucide-react";
import { copyMarkdown } from "../../lib/ipc";
import { Button, type ButtonSize, type ButtonVariant } from "./Button";

export interface CopyTriggerProps {
  text: string;
  label?: string;
  copiedLabel?: string;
  variant?: ButtonVariant;
  size?: ButtonSize;
  disabled?: boolean;
  className?: string;
}

export function CopyTrigger({
  text,
  label = "Copy",
  copiedLabel = "Copied",
  variant = "secondary",
  size = "sm",
  disabled = false,
  className = "",
}: CopyTriggerProps) {
  const [copied, setCopied] = useState(false);

  async function handleCopy() {
    if (!text || disabled) return;
    try {
      await copyMarkdown(text);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      // Clipboard error is non-fatal in headless browser environments.
    }
  }

  return (
    <Button
      variant={copied ? "primary" : variant}
      size={size}
      disabled={disabled || !text}
      onClick={() => void handleCopy()}
      icon={copied ? <Check size={14} strokeWidth={2} /> : <Copy size={14} strokeWidth={1.75} />}
      className={className}
    >
      {copied ? copiedLabel : label}
    </Button>
  );
}
