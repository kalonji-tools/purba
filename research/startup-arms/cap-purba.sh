#!/usr/bin/env bash
# usage: cap.sh ARM [launch-dir-settings.json] ; arm's ~/.claude edits come from arm-ARM.sh CLAUDE_DIR KT_DIR
set -euo pipefail
B=$(dirname "$(readlink -f "$0")")
H=/home/snregales
F=$H/.local/share/purba-1378-fixture
T=$B/run-$1
rm -rf "$T"
mkdir -p "$T"/{kt,tmp,out,claude}
for e in CLAUDE.md settings.json skills plugins ponytail-modes ponytail-statusline.sh .ponytail-active cache; do [[ -e $H/.claude/$e ]] && cp -a "$H/.claude/$e" "$T/claude/"; done
SL=-home-snregales-Projects-kalonji-tools
mkdir -p "$T/claude/projects/$SL/memory"
cp -a $H/.claude/projects/$SL/memory/MEMORY.md "$T/claude/projects/$SL/memory/"
jq '.mcpServers={}' $H/.claude.json >"$T/claude.json"
# a made-up login: the sandbox has no network, nothing leaves it
echo '{"claudeAiOauth":{"accessToken":"fake","refreshToken":"fake","expiresAt":4102444800000,"scopes":["user:inference","user:profile","user:sessions:claude_code","user:mcp_servers"],"subscriptionType":"max"}}' >"$T/claude/.credentials.json"
mkdir -p "$T/kt/purba"
echo x >"$T/kt/purba/README.md"
[[ -f $B/arms/arm-$1.sh ]] && bash "$B/arms/arm-$1.sh" "$T/claude" "$T/kt"
N=$(readlink -f /home/snregales/.local/share/mise/installs/node/24.21.0/bin/node)
C=$(readlink -f "$(command -v claude)")
cat >"$T/tmp/go.sh" <<G
$N /tmp/server.mjs /tmp/out & sleep 1
timeout 45 script -q -c "$C 'Say OK.' --allowedTools Agent" /dev/null </dev/null >/tmp/out/tty.txt 2>&1 || true
G
cp "$B/server.mjs" "$T/tmp/"
mkdir -p "$T/tmp/out" "$T/up" "$T/wk"
bwrap --ro-bind / / --dev /dev --proc /proc --tmpfs /run/user --bind "$T/tmp" /tmp --overlay-src $H --overlay "$T/up" "$T/wk" $H \
	--bind "$T/claude" $H/.claude --bind "$T/claude.json" $H/.claude.json --bind "$T/kt" $H/Projects/kalonji-tools --unshare-net --unshare-pid --die-with-parent --chdir $H/Projects/kalonji-tools/purba \
	env -i HOME=$H USER=snregales PATH="$PATH" SHELL="$(command -v bash)" TERM=xterm-256color LANG=C.UTF-8 NIX_LD="${NIX_LD:-}" NIX_LD_LIBRARY_PATH="${NIX_LD_LIBRARY_PATH:-}" \
	DISABLE_AUTOUPDATER=1 ANTHROPIC_BASE_URL=http://127.0.0.1:8123 "$(command -v bash)" /tmp/go.sh
ls "$T/tmp/out"
for f in "$T"/tmp/out/req-*.json; do jq -c --arg f "${f##*/}" '{f:$f,model,tools:(.tools//[]|length),toolch:(.tools//[]|tostring|length),sysch:(.system//""|tostring|length),msgch:(.messages|tostring|length)}' "$f"; done
