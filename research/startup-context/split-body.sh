#!/usr/bin/env bash
# Split one Messages API request body (as OTEL_LOG_RAW_API_BODIES=file:<dir> writes it)
# into the parts of a session's startup context, and print the characters of each part
# with a token estimate of chars / 3.1. The rate 3.1 is calibrated, not exact: /context
# counts the skill listing at 3.08 chars a token, and two pairs of requests whose measured
# totals differ by known parts give 3.13 and 3.19. Prose with emoji runs denser.
#
# Usage: split-body.sh <request.json> [measured-input-tokens]
#   measured-input-tokens: input + cache write + cache read from the response file
# Prints only sizes and the label of each part, never the content.
set -euo pipefail

body="$1"
tokens="${2:-0}"

{
	jq -r '.system[1:] | map(.text | length) | add | "system prompt\t\(.)"' "$body"
	jq -r '.tools[] | "tool \(.name // .type)\(if .defer_loading then " (deferred stub)" else "" end)\t\(tojson | length)"' "$body"
	# The first user message: instruction files, then context reminders, then the task.
	jq -r '.messages[0].content
		| (if type == "string" then [{text: .}] else . end)[]
		| .text // "" | . as $text
		| (if test("^<system-reminder>\nCodebase and user instructions") then "CLAUDE.md + auto-memory index"
			elif test("# userEmail") then "user context (email, date)"
			elif test("^<system-reminder>\nAttribution") then "commit attribution reminder"
			elif test("SubagentHandback") then "subagent hand-back reminder"
			else "task prompt" end) + "\t\($text | length)"' "$body"
	# The system message after it: hook output and the listings, split at their headings.
	jq -r '.messages[1].content[] | select(.type == "text") | .text' "$body" | awk '
		function flush() { if (label != "") total[label] += size; size = 0 }
		/^SessionStart:startup hook success: PONYTAIL/ { flush(); label = "hook: ponytail SessionStart" }
		/^SessionStart hook additional context: <EXTREMELY_IMPORTANT>/ { flush(); label = "hook: superpowers SessionStart" }
		/^SubagentStart hook additional context/ { flush(); label = "hook: ponytail SubagentStart" }
		/^# Environment/ { flush(); label = "environment section" }
		/^The following tools just became available/ { flush(); label = "MCP tools loaded (names)" }
		/^The following deferred tools are now available/ { flush(); label = "deferred tool names" }
		/^The following MCP servers are still connecting/ { flush(); label = "MCP servers still connecting" }
		/^# MCP Server Instructions/ { flush(); label = "MCP server instructions" }
		/^Available agent types for the Agent tool/ { flush(); label = "agent-type listing" }
		/^# Artifact tool instructions/ { flush(); label = "Artifact tool instructions" }
		/^The following skills are available for use with the Skill tool/ { flush(); label = "skill listing" }
		{ size += length($0) + 1 }
		END { flush(); for (name in total) printf "%s\t%d\n", name, total[name] }'
	jq -r '.messages[1].content[] | select(.type == "tool_addition") | "tool \(.tool.definition.name) (MCP, added)\t\(tojson | length)"' "$body"
} | awk -F'\t' -v tokens="$tokens" '
	{
		printf "%-44s %7d chars %7d tokens (estimate)\n", $1, $2, $2 / 3.1
		all += $2
	}
	END {
		printf "%-44s %7d chars %7d tokens (estimate)\n", "sum of the parts", all, all / 3.1
		printf "%-44s %7s       %7d tokens (measured)\n", "the request", "", tokens
	}'
