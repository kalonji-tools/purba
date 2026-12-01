#!/run/current-system/sw/bin/bash
# PreToolUse guard for the probe: log the tool call, deny it, and stop the session.
# Exit 2 is also a block, so a failure below still denies the call.
log=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/9da6d0f2-eae4-4c54-bfc7-2a4752dbf2e9/scratchpad/fork/hook.log
/run/current-system/sw/bin/cat >>"$log" || exit 2
echo >>"$log"
echo '{"continue":false,"stopReason":"probe 1377: the first tool call halts the trial","hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"probe 1377: no tool runs"}}'
