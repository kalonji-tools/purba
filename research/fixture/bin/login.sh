#!/usr/bin/env bash
# Run by the person. Copies the access token only, without the refresh token, so a trial cannot rotate the real login.
set -euo pipefail
umask 077
L=/home/snregales/.local/share/purba-1378-fixture/login.json
jq '{claudeAiOauth: (.claudeAiOauth | del(.refreshToken))}' /home/snregales/.claude/.credentials.json >"$L"
echo "access token valid until $(jq -r '.claudeAiOauth.expiresAt/1000|todate' "$L")"
