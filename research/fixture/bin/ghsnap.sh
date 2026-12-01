#!/usr/bin/env bash
# Snapshot what GitHub held at a cut. usage: ghsnap.sh OUT AT PR "issues" "runs"
set -euo pipefail
O=$1 AT=$2 PR=$3
mkdir -p "$O"
N=kalonji-tools/purba
ver() { # node kind number -> body at AT
	gh api graphql -f query="query(\$n:Int!){repository(owner:\"kalonji-tools\",name:\"purba\"){x:$1(number:\$n){title body state author{login} createdAt userContentEdits(first:100){nodes{editedAt diff}}}}}" -F n="$2" \
		--jq ".data.repository.x|\"# \"+.title+\"\n\nauthor: \"+.author.login+\"\n\n\"+(([.userContentEdits.nodes[]|select(.editedAt<=\"$AT\")]|sort_by(.editedAt)|last.diff)//.body)"
}
comments() {
	gh api graphql --paginate -f query="query(\$n:Int!){repository(owner:\"kalonji-tools\",name:\"purba\"){x:$1(number:\$n){comments(first:100){nodes{databaseId url createdAt author{login} body userContentEdits(first:50){nodes{editedAt diff}}}}}}}" -F n="$2" \
		--jq ".data.repository.x.comments.nodes[]|select(.createdAt<=\"$AT\")|[.databaseId,(\"author: \"+.author.login+\"  created: \"+.createdAt+\"\n\"+.url+\"\n\n\"+((([.userContentEdits.nodes[]|select(.editedAt<=\"$AT\")]|sort_by(.editedAt)|last.diff)//.body)))]|@json" |
		while read -r l; do jq -r '.[1]' <<<"$l" >"$O/comment-$(jq -r '.[0]' <<<"$l").md"; done
}
ver pullRequest "$PR" >"$O/pr-$PR.md"
comments pullRequest "$PR"
for i in $4; do
	ver issue "$i" >"$O/issue-$i.md"
	comments issue "$i"
done
for r in $5; do
	gh run view "$r" -R $N --json headSha,conclusion,jobs --jq '{headSha,conclusion,jobs:[.jobs[]|{name,conclusion}]}' >"$O/run-$r.json"
	gh run view "$r" -R $N --log-failed >"$O/run-$r-failed.log" 2>/dev/null || true
done
find "$O" -type f -printf '%f %s\n' | sort
