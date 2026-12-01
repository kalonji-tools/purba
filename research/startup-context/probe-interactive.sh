#!/usr/bin/env bash
# The same session as probe.sh, but interactive: `script` gives claude a terminal, the
# prompt goes in as the first message, and `timeout` ends the session. The tool set and
# system prompt of an interactive session differ from those of `claude -p`.
#
# Usage: probe-interactive.sh <scratch-home> <body-dir> <worktree> [seconds]
#   <scratch-home> also needs a copy of ~/.claude.json, which holds the onboarding and
#   folder-trust answers that would otherwise stop the session at a dialog.
set -euo pipefail

scratch_home="$1"
body_dir="$2"
worktree="$3"
seconds="${4:-150}"
mkdir -p "$body_dir"

prompt="Do exactly these steps. 1. In one message, call the Agent tool twice: once with \
subagent_type Explore and once with subagent_type general-purpose, each with the prompt \
'Reply with the single word OK. Use no tools.' 2. After both return, use the Read tool on \
$worktree/README.md with limit 1. 3. Reply with the single word DONE."

claude_bin="$(command -v claude)"
cd /home/snregales/Projects/kalonji-tools
# `timeout` ends the session on purpose, so its exit status 124 is the expected one.
# `script` runs the command in $SHELL; bash keeps the PATH that env passes.
env -i HOME="$scratch_home" PATH="$PATH" SHELL="$(command -v bash)" TERM=xterm-256color \
	DISABLE_AUTOUPDATER=1 \
	CLAUDE_CODE_ENABLE_TELEMETRY=1 OTEL_METRICS_EXPORTER=none OTEL_LOGS_EXPORTER=console \
	OTEL_LOG_RAW_API_BODIES="file:$body_dir" \
	timeout "$seconds" script -q -c "$claude_bin $(printf '%q' "$prompt")" /dev/null || true
