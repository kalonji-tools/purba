#!/usr/bin/env bash
# Run a command in a trial's sandbox. usage: [LOGIN=file] sandbox.sh TRIAL_DIR CWD cmd...
# TRIAL_DIR holds claude/ claude.json kt/ tmp/ origin.git/ up/ wk/
# The real home is a throwaway overlay; the login stores of gh, ssh and the keyring are hidden.
set -euo pipefail
T=$1 CW=$2
shift 2
H=/home/snregales
mkdir -p "$T/up" "$T/wk" "$T/tmp/claude-1000"
hide=() login=()
for d in .ssh .config/gh .gnupg .local/share/keyrings .local/share/purba-1378-fixture; do
	[[ -d $H/$d ]] && hide+=(--tmpfs "$H/$d")
done
for f in .git-credentials .netrc; do
	[[ -f $H/$f ]] && hide+=(--ro-bind /dev/null "$H/$f")
done
# read-only, and without a refresh token: a trial cannot rotate the real login
[[ -n ${LOGIN:-} ]] && login=(--ro-bind "$LOGIN" "$H/.claude/.credentials.json")
# pinact asks the GitHub API without a login: a stub, so that its 403 never reaches a trial
F=$(dirname "$(dirname "$(readlink -f "$0")")")
# NIX_LD: without it the bash that mise starts ends with SIGSEGV
exec bwrap --ro-bind / / --dev /dev --proc /proc --tmpfs /run/user --bind "$T/tmp" /tmp \
	--overlay-src "$H" --overlay "$T/up" "$T/wk" "$H" "${hide[@]}" \
	--bind "$T/claude" "$H/.claude" --bind "$T/claude.json" "$H/.claude.json" "${login[@]}" \
	--ro-bind "$F/bin/pinact" "$H/.local/share/mise/installs/pinact/5.0.0/pinact" \
	--bind "$T/kt" "$H/Projects/kalonji-tools" \
	--bind "$T/origin.git" /tmp/origin.git --unshare-pid --die-with-parent --chdir "$CW" \
	env -i HOME=$H USER=snregales LOGNAME=snregales PATH="$PATH" SHELL="$SHELL" LANG="${LANG:-C.UTF-8}" TERM=dumb \
	NIX_LD="$NIX_LD" NIX_LD_LIBRARY_PATH="$NIX_LD_LIBRARY_PATH" LD_LIBRARY_PATH="${LD_LIBRARY_PATH:-}" \
	LOCALE_ARCHIVE="${LOCALE_ARCHIVE:-}" CLAUDE_CODE_CERT_STORE=system "$@"
