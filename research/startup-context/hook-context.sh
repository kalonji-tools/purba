#!/usr/bin/env bash
# Measure the context text that each SessionStart (and SubagentStart) hook of the
# enabled plugins injects. Runs each hook command as Claude Code would, with '{}' on
# stdin, under a scratch HOME so no hook writes into the real ~/.claude.
#
# Usage: hook-context.sh <scratch-home> <plugin-cache-dir> <launch-dir>
#   <scratch-home>      a directory to use as HOME (a copy of ~/.claude/settings.json
#                       at <scratch-home>/.claude/settings.json keeps the hooks' reads real)
#   <plugin-cache-dir>  ~/.claude/plugins/cache (read only)
#   <launch-dir>        the directory a session starts in; ponytail maps the code under it
# Prints: hook, event, characters of additionalContext, and a token estimate (chars / 4).
set -euo pipefail

scratch_home="$1"
cache="$2"
cd "$3"
superpowers="$cache/superpowers-marketplace/superpowers/7.0.0"
ponytail="$cache/ponytail/ponytail/5.3.3"

run_hook() {
	local plugin_root="$1"
	shift
	echo '{}' | env -i HOME="$scratch_home" PATH="$PATH" CLAUDE_PLUGIN_ROOT="$plugin_root" "$@"
}

measure() {
	local name="$1" event="$2" output="$3" text
	# A SessionStart hook may print plain text, which Claude Code adds as context as is.
	if ! text="$(printf '%s' "$output" | jq -er '.hookSpecificOutput.additionalContext // .additionalContext // ""' 2>/dev/null)"; then
		text="$output"
	fi
	local characters
	characters="$(printf '%s' "$text" | wc -m)"
	printf '%-24s %-14s %6d chars  ~%5d tokens (estimate: chars/4)\n' \
		"$name" "$event" "$characters" "$((characters / 4))"
}

ponytail_js() {
	printf "require(require('path').join(process.env.CLAUDE_PLUGIN_ROOT, 'hooks/%s'))" "$1"
}

measure superpowers SessionStart \
	"$(run_hook "$superpowers" bash "$superpowers/hooks/run-hook.cmd" session-start)"
measure ponytail SessionStart \
	"$(run_hook "$ponytail" node -e "$(ponytail_js ponytail-activate.js)")"
measure ponytail SubagentStart \
	"$(run_hook "$ponytail" node -e "$(ponytail_js ponytail-subagent.js)")"
measure ponytail UserPromptSubmit \
	"$(run_hook "$ponytail" node -e "$(ponytail_js ponytail-mode-tracker.js)")"
