#!/usr/bin/env bash
# Install the pinned OpenSpec CLI in Claude Code cloud sessions, so the
# project skills in .claude/skills can run `openspec`. Local machines keep
# their own install; see docs/adr/0058-project-openspec-skills.md.
set -euo pipefail

OPENSPEC_VERSION="2.3.0"

if [ "${CLAUDE_CODE_REMOTE:-}" != "true" ]; then
  exit 0
fi

if command -v openspec >/dev/null 2>&1 && [ "$(openspec --version 2>/dev/null)" = "$OPENSPEC_VERSION" ]; then
  exit 0
fi

npm install -g --silent "@fission-ai/openspec@${OPENSPEC_VERSION}" >&2
echo "Installed openspec $(openspec --version)" >&2
