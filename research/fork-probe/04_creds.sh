#!/usr/bin/env bash
# Run by the person: give the scratch HOME the login, owner-only. 06_cleanup.sh deletes it.
set -euo pipefail
H=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/9da6d0f2-eae4-4c54-bfc7-2a4752dbf2e9/scratchpad/fork/home
install -m 600 /home/snregales/.claude/.credentials.json "$H/.claude/.credentials.json"
echo "copied; token expires $(jq -r '.claudeAiOauth.expiresAt/1000|todate' "$H/.claude/.credentials.json")"
