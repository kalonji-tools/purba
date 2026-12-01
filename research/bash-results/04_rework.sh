#!/usr/bin/env bash
# Table 3: turns of rework, and their price in context tokens.
#   refused commit: a call that runs `git commit` and fails (is_error) or prints a failed prek hook
#                   (`- hook id:` or `...Failed`), followed by another `git commit` call within the
#                   next 10 Bash calls of the same transcript file
#   failed re-run:  any other failed call (is_error) whose command, after cd/env is stripped, shares
#                   its first 40 chars with one of the next 3 Bash calls of the same file
# Price: the context tokens (input + cache write + cache read) of the responses, deduped on message id,
#   from data/dedup.jsonl of the token audit (research/token-audit/04_dedup.sh).
#   retry  = the responses that issued the retry
#   span   = every response after the failed call's response, up to and including the retry's
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/bash-results/data
AUDIT=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/token-audit/data
L="$(cd "$(dirname "$0")" && pwd)"
R="$L/report"
mkdir -p "$R"
jq -c '{id, c: (.i + .cc + .cr), w}' "$AUDIT/dedup.jsonl" >"$D/price.jsonl"

# events: one row per failed call that is retried, keyed on the failed call id (a copy in a resumed file collapses)
jq -nc '
  [inputs] | group_by(.f)[] | sort_by([.ln, .id]) as $c
  | range(0; $c | length) as $i | $c[$i] as $a
  | select($a.err or ($a.gc and $a.prek))
  | if $a.gc then
      (first($c[$i + 1:$i + 11][] | select(.gc)) // null) as $b
      | select($b != null) | {type: "refused commit", why: (if $a.prek then "prek hook" else $a.ek end), a: $a, b: $b}
    else
      (first($c[$i + 1:$i + 4][] | select(.s[0:40] == $a.s[0:40])) // null) as $b
      | select($b != null) | {type: "failed re-run", why: $a.ek, a: $a, b: $b}
    end
  | {type, why, kind: .a.kind, f: .a.f, id: .a.id, lna: .a.ln, mida: .a.mid, lnb: .b.ln, midb: .b.mid}
' "$D/calls.jsonl" | jq -sc 'unique_by(.id)[]' >"$D/events.jsonl"

jq -nr --slurpfile P "$D/price.jsonl" --slurpfile F "$D/firsts.jsonl" --slurpfile E "$D/events.jsonl" -L "$L" '
  include "lib";
  ($P | map({key: .id, value: .}) | from_entries) as $price
  | ($P | map(.c) | add) as $TC | ($P | map(.w) | add) as $TW | ($P | length) as $TN
  | ($F | group_by(.f) | map({key: .[0].f, value: .}) | from_entries) as $byfile
  | def span: . as $e | [$byfile[$e.f][] | select(.ln > $e.lna and .ln <= $e.lnb) | .mid];
    def cost($mids): [$mids | unique[] | $price[.] | select(. != null)] as $r
      | [($r | length), ($r | map(.c) | add // 0), ($r | map(.w) | add // 0)];
    def row($label; $ev):
      cost([$ev[].midb]) as $retry | cost([$ev[] | span[]]) as $span
      | [$label, ($ev | length), $retry[0], ($retry[1] | M), ($span[0]), ($span[1] | M),
         ($span[1] / $TC * 100 * 10 | round / 10), ($span[2] / $TW * 100 * 10 | round / 10)];
    (["event","events","retry resp","retry Mctx","span resp","span Mctx","span % ctx","span % price"] | @tsv),
    (($E | group_by(.type))[] as $g | row($g[0].type; $g) | @tsv),
    (row("both"; $E) | @tsv),
    "",
    (["event","why","events"] | @tsv),
    ($E | group_by([.type, .why])[] | [.[0].type, (.[0].why // "-"), length] | @tsv),
    "",
    "failed re-runs by kind of command (top 10):",
    ($E | map(select(.type == "failed re-run")) | group_by(.kind) | sort_by(-length)[:10][] | [.[0].kind, length] | @tsv)
' | column -t -s $'\t' >"$D/3_table.txt"

{
	echo "== 3. Turns of rework, priced in the context tokens of the responses (deduped on message id)"
	jq -sr 'include "lib"; "all responses: \(length), context \(map(.c) | add | M)M tokens"' -L "$L" "$D/price.jsonl"
	cat "$D/3_table.txt"
	echo
	echo "refused commits among all commit calls (deduped on tool_use_id):"
	jq -sr 'unique_by(.id) | map(select(.gc)) as $g
    | "commit calls \($g | length); failed or prek-refused \([$g[] | select(.err or .prek)] | length); is_error alone \([$g[] | select(.err)] | length)"' "$D/calls.jsonl"
	echo "Bash calls that failed (is_error), deduped: $(jq -s 'unique_by(.id) | map(select(.err)) | length' "$D/calls.jsonl")"
} >"$R/3_rework.txt"
# column -t pads the last column with spaces
sed -i 's/[[:space:]]*$//' "$R/3_rework.txt"
cat "$R/3_rework.txt"
