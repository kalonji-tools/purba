#!/usr/bin/env bash
# PROTOTYPE for #1361: assemble three layouts of the #1353 post pass from the kept fragments.
set -euo pipefail
cd "$(dirname "$0")"

HEAD_LINE='**Head** [`79a5482e`](https://github.com/kalonji-tools/purba/commit/79a5482eff355e91a76e2a4b71023cec02806d13) · base `e8d78d67` · adds three cases to `tests/kinds.bats`, and changes no other file.'
COVERAGE="$(sed '3,4d' f_coverage.md)" # Read, Unmeasured, not judged (the prose line moves to its row)
PROSE='`mise run list:records -- --added '"'"'docs/decisions/*.md'"'"'` prints no line, so nothing is judged.'
NAMED="$(cat named.md)"
EVERY='**On every pull request:** 20 records. `mise run list:records` prints them again from the head.'
STALE='**May hold a stale sentence:** 91 lines. `mise run list:records` prints them again from the head.'

banner() { printf '> **PROTOTYPE %s of 3** for #1361, a re-layout of [the pass on #1353](https://github.com/kalonji-tools/purba/pull/1353#issuecomment-7306272159). It is not a pass.\n\n' "$1"; }

table() { # $1 = anchor prefix
  local p=$1
  cat <<EOF
| | Part | Result | Detail |
|---|---|---|---|
| ❌ | Breaches | 2, both fixed in the body edit of 09:08:09Z | [↓ breaches](#user-content-$p-breaches) |
| ✅ | Records (step 3) | no breach · 3 held by ⚖ judgement | [↓ records](#user-content-$p-records) |
| ✅ | Prose (step 4) | no line to judge | this row |
| ❌ | Claims (step 5) | the 2 breaches · 1 held by ⚖ judgement | [↓ claims](#user-content-$p-claims) |
| ✅ | Remove or improve | nothing to remove · 2 to improve | [↓ improve](#user-content-$p-improve) |
| ⚪ | Lists of records | 20 on every PR · 23 named · 91 may hold a stale sentence | [↓ lists](#user-content-$p-lists) |
| ⚪ | Coverage | what the pass read · 1 unmeasured · 3 not judged | [↓ coverage](#user-content-$p-coverage) |
EOF
}

# A: index table, then every part open under its own heading
{
  banner A
  echo '## Post pass of `79a5482e`: 2 breaches, both fixed'
  echo '<a id="a-index"></a>'; echo
  echo "$HEAD_LINE"; echo
  table a; echo
  sec() { printf '<a id="a-%s"></a>\n\n### %s\n\n%s\n\n[↑ index](#user-content-a-index)\n\n' "$1" "$2" "$3"; }
  sec breaches 'Breaches' "$(cat f_breaches.md)"
  sec records 'Records (step 3): no breach' "$(cat f_records.md)"
  sec claims 'Claims (step 5)' "The 2 breaches above. $(cat f_claims.md)"
  sec improve 'Remove or improve' "$(cat f_improve.md)"
  sec lists 'Lists of records' "$EVERY

**Named by this change:** 23 records.

$NAMED

$STALE"
  sec coverage 'Coverage' "$COVERAGE"
  echo 'Assisted-by: Claude:claude-opus-5-5'
} > layout-a.md

# B: index table, breaches open, every other part folded
{
  banner B
  echo '## Post pass of `79a5482e`: 2 breaches, both fixed'
  echo '<a id="b-index"></a>'; echo
  echo "$HEAD_LINE"; echo
  table b; echo
  printf '<a id="b-breaches"></a>\n\n### Breaches\n\n%s\n\n' "$(cat f_breaches.md)"
  fold() { printf '<details><summary><a id="b-%s"></a><b>%s</b></summary>\n\n%s\n\n[↑ index](#user-content-b-index)\n\n</details>\n\n' "$1" "$2" "$3"; }
  fold records 'Records (step 3): no breach · 3 ⚖' "$(cat f_records.md)"
  fold claims 'Claims (step 5): the 2 breaches · 1 ⚖' "$(cat f_claims.md)"
  fold improve 'Remove or improve: nothing to remove · 2 to improve' "$(cat f_improve.md)"
  fold lists 'Lists of records: 20 · 23 named · 91' "$EVERY

**Named by this change:** 23 records.

$NAMED

$STALE"
  fold coverage 'Coverage: 1 unmeasured · 3 not judged' "$COVERAGE"
  echo 'Assisted-by: Claude:claude-opus-5-5'
} > layout-b.md

# C: no table; each index row IS a fold, so the closed comment is the index
{
  banner C
  echo '## Post pass of `79a5482e`: 2 breaches, both fixed'; echo
  echo "$HEAD_LINE"; echo
  row() { printf '<details%s><summary><a id="c-%s"></a>%s</summary>\n\n%s\n\n</details>\n\n' "$1" "$2" "$3" "$4"; }
  row ' open' breaches '❌ <b>Breaches</b> · 2, both fixed in the body edit of 09:08:09Z' "$(cat f_breaches.md)"
  row '' records '✅ <b>Records (step 3)</b> · no breach · 3 held by ⚖ judgement' "$(cat f_records.md)"
  row '' prose '✅ <b>Prose (step 4)</b> · no line to judge' "$PROSE"
  row '' claims '❌ <b>Claims (step 5)</b> · the 2 breaches · 1 held by ⚖ judgement' "$(cat f_claims.md)"
  row '' improve '✅ <b>Remove or improve</b> · nothing to remove · 2 to improve' "$(cat f_improve.md)"
  row '' lists '⚪ <b>Lists of records</b> · 20 on every PR · 23 named · 91 may hold a stale sentence' "$EVERY

**Named by this change:** 23 records.

$NAMED

$STALE"
  row '' coverage '⚪ <b>Coverage</b> · what the pass read · 1 unmeasured · 3 not judged' "$COVERAGE"
  echo 'Assisted-by: Claude:claude-opus-5-5'
} > layout-c.md

# C2: C without marks; the person read ❌ on fixed breaches as "not fixed", and ✅/⚪ raised the same question
sed -e 's/❌ //; s/✅ //; s/⚪ //; s/⚖ //g' \
    -e 's/· the 2 breaches ·/· 2 breaches, both fixed ·/' -e 's/id="c-/id="c2-/' \
    -e 's/PROTOTYPE C of 3\*\*/PROTOTYPE C2** (C without marks)/' layout-c.md > layout-c2.md

wc -c source.md layout-*.md
