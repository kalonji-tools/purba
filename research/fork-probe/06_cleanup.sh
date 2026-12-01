#!/usr/bin/env bash
# Remove exactly what 03/04 created: the scratch HOME (with its login copy) and the worktree clone.
set -euo pipefail
S=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/9da6d0f2-eae4-4c54-bfc7-2a4752dbf2e9/scratchpad/fork
rm -f "${S:?}/home/.claude/.credentials.json"
rm -rf "${S:?}/home"
rm -rf /home/snregales/Projects/kalonji-tools/purba.fix-1346-a-module-hook-names-no-place
echo cleaned
