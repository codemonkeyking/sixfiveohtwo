# 58. Commit the OpenSpec skills and install the CLI in cloud sessions

Date: 2026-12-13

## Status

Accepted

## Context

OpenSpec drives every change in this repository, but its agent skills were installed globally on one machine (`~/.agents/skills`, OpenSpec v2.3.0). Claude Code cloud sessions start from a fresh clone, so they saw no OpenSpec skills and had no `openspec` CLI. Those sessions wrote changes under `openspec/changes/archive/` by hand instead of following the propose, apply and archive workflows. The local skills also carry hand-added "Token cost" guidance that matches the rules in `AGENTS.md`.

## Decision

- Commit the skills at project scope, laid out as `openspec init --tools claude --scope project` writes them: files in `.agents/skills/`, linked from `.claude/skills/` where Claude Code reads them. Keep the "Token cost" lines in `openspec`, `openspec-propose`, `openspec-apply-change` and `openspec-archive-change`.
- Add a `SessionStart` hook (`.claude/hooks/install-openspec.sh`, registered in `.claude/settings.json`) that installs `@fission-ai/openspec@2.3.0` with npm when `CLAUDE_CODE_REMOTE=true` and that version is not already present. It does nothing on local machines.

## Consequences

- Cloud and local sessions load the same skills, versioned with the code, and cloud sessions can run `openspec` commands.
- A machine that also has the global skills sees both copies until the global ones are removed.
- `openspec update` regenerates the skills and drops the "Token cost" lines; re-add them, or rely on the same rules in `AGENTS.md`. Moving to a newer OpenSpec means updating the skills and `OPENSPEC_VERSION` in the hook together.
- Each cloud session that lacks the CLI spends a few seconds on the npm install at start.
