#!/usr/bin/env python3
"""Generate deterministic test manifest entries."""

def build_manifest(items: list[str]) -> dict[str, int]:
    return {name: idx for idx, name in enumerate(sorted(items))}
