#!/usr/bin/env bash
# One live headless session under a scratch HOME, with each Messages API request body
# written to disk (OTEL_LOG_RAW_API_BODIES=file:<dir>, a documented Claude Code variable).
# The session spawns an Explore and a general-purpose subagent, then reads one file in a
# purba worktree, so the bodies hold the startup of all three and the nested CLAUDE.md.
#
# Usage: probe.sh <scratch-home> <body-dir> <worktree>
#   <scratch-home>  a copy of what the session needs: .claude/settings.json, .claude/CLAUDE.md,
#                   .claude/plugins, .claude/skills, .agents/skills, the MEMORY.md index,
#                   .claude/.credentials.json (delete it after the run)
#   <body-dir>      where the request bodies land
#   <worktree>      a purba worktree under the launch directory
# Runs from /home/snregales/Projects/kalonji-tools, the launch directory of a main session.
set -euo pipefail

scratch_home="$1"
body_dir="$2"
worktree="$3"
mkdir -p "$body_dir"

prompt="Do exactly these steps. 1. In one message, call the Agent tool twice: once with \
subagent_type Explore and once with subagent_type general-purpose, each with the prompt \
'Reply with the single word OK. Use no tools.' 2. After both return, use the Read tool on \
$worktree/README.md with limit 1. 3. Reply with the single word DONE."

cd /home/snregales/Projects/kalonji-tools
env -i HOME="$scratch_home" PATH="$PATH" TERM=dumb DISABLE_AUTOUPDATER=1 \
	CLAUDE_CODE_ENABLE_TELEMETRY=1 OTEL_METRICS_EXPORTER=none OTEL_LOGS_EXPORTER=console \
	OTEL_LOG_RAW_API_BODIES="file:$body_dir" \
	claude -p "$prompt" --output-format json
