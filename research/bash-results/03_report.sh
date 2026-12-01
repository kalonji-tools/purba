#!/usr/bin/env bash
# Tables 1, 2, 4 and 5 from data/calls.jsonl and data/tools.jsonl. Bash calls deduped on tool_use_id.
# Prints sizes and the first 60 chars of a masked command, never a result's text.
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/bash-results/data
L="$(cd "$(dirname "$0")" && pwd)"
R="$L/report"
mkdir -p "$R"
jq -sc 'unique_by(.id)' "$D/calls.jsonl" >"$D/bash.json"

{
	echo "== 1. Bash results by kind of command (first program after cd/env/export/mise exec; a loop takes its body's kind)"
	jq -r -L "$L" 'include "lib";
    # calls, Mchars, % of Bash chars, K chars per call, failed calls, p90 K chars
    def cols($T): (map(.n) | add) as $n
      | [length, ($n | M), ($n / $T * 100 | round), ($n / length | K1),
         ([.[] | select(.err)] | length), (map(.n) | pct(0.9) | K1)];
    (map(.n) | add) as $T
    | "Bash: \(length) calls, \($T | M)M chars",
      "",
      (["group","calls","Mchars","%chars","Kchars/call","%err","p90 Kchars"] | @tsv),
      (group_by(.kind | group) | sort_by(-(map(.n) | add))[]
       | cols($T) as $c | [(.[0].kind | group), $c[0], $c[1], $c[2], $c[3], ($c[4] / $c[0] * 100 | round), $c[5]] | @tsv),
      "",
      (["kind","calls","Mchars","%chars","Kchars/call","%err","p90 Kchars"] | @tsv),
      (group_by(.kind) | sort_by(-(map(.n) | add))[] | select(length >= 50)
       | cols($T) as $c | [.[0].kind, $c[0], $c[1], $c[2], $c[3], ($c[4] / $c[0] * 100 | round), $c[5]] | @tsv)
  ' "$D/bash.json" | column -t -s $'\t'
	echo "(kinds with fewer than 50 calls are left out of the second table)"
	echo
	echo "== 1b. 'other': the first programs with the most chars"
	jq -r -L "$L" 'include "lib";
    (map(.n) | add) as $T
    | [.[] | select(.kind == "other") | . + {p: (.s | prog)}]
    | (["program","calls","Mchars","%chars","%err"] | @tsv),
      (group_by(.p) | sort_by(-(map(.n) | add))[:12][]
       | [(.[0].p | mask | .[0:20]), length, (map(.n) | add | M), ((map(.n) | add) / $T * 100 | round),
          (([.[] | select(.err)] | length) / length * 100 | round)] | @tsv)
  ' "$D/bash.json" | column -t -s $'\t'
	echo
	echo "loops (for/while) classified by their body:"
	jq -r -L "$L" 'include "lib"; [.[] | select(.s | prog | . == "for" or . == "while")]
    | "\(length) calls, \(map(.n) | add | M)M chars"' "$D/bash.json"
} >"$R/1_kinds.txt"

{
	echo "== 2. The 20 largest Bash results (first 60 chars of the command after cd/env; secrets and ids masked)"
	jq -r -L "$L" 'include "lib";
    (["rank","Kchars","kind","err","persisted","command (60 chars)"] | @tsv),
    (sort_by(-.n)[:20] | to_entries[]
     | [(.key + 1), (.value.n | K1), .value.kind, .value.err, (.value.pers != null), (.value.s[0:60] | mask)] | @tsv)
  ' "$D/bash.json" | column -t -s $'\t'
} >"$R/2_largest.txt"

{
	echo "== 4. Calls that search or read the tree, beside the Read, Grep and Glob tools"
	jq -sr -L "$L" 'include "lib"; "all tool results: \(length) calls, \(map(.n) | add | M)M chars"' "$D/tools.jsonl"
	echo 'target is a heuristic on the command text: a path under /tmp/ or $S/ is scratch, under .claude/ is ~/.claude, the rest is the tree'
	jq -r -n -L "$L" --slurpfile B "$D/bash.json" 'include "lib";
    [inputs] as $all | ($all | map(.n) | add) as $T
    | ([$B[0][] | select(.kind | searchread)] | map(. + {row: ("Bash " + .kind), t: (.s | target)}))
      + ([$B[0][] | select(.showpath)] | map(. + {row: "Bash git show rev:path", t: "tree"}))
      + ([$all[] | select(.name == "Read" or .name == "Grep" or .name == "Glob")]
         | map(. + {row: ("tool " + .name), t: (.c // "" | target)}))
    | . as $rows
    | def cols: (map(.n) | add) as $n
        | [length, ($n | M), ($n / $T * 100 | round), ($n / length | K1)]
          + (["tree","scratch","~/.claude"] as $ts | [$ts[] as $t | [.[] | select(.t == $t) | .n] | add // 0 | M]);
      (["row","calls","Mchars","% of all tool chars","Kchars/call","tree M","scratch M","~/.claude M"] | @tsv),
      (group_by(.row) | sort_by(-(map(.n) | add))[] | [.[0].row] + cols | @tsv),
      (["subtotal without git show"] + ([$rows[] | select(.row != "Bash git show rev:path")] | cols) | @tsv),
      (["total with git show rev:path"] + ($rows | cols) | @tsv)
  ' "$D/tools.jsonl" | column -t -s $'\t'
} >"$R/4_search_read.txt"

{
	echo "== 5. Is there a size ceiling? Bash results by size band, valid (is_error false) and failed"
	jq -r -L "$L" 'include "lib";
    def band: if . < 1000 then "a <1K" elif . < 2000 then "b 1-2K" elif . < 5000 then "c 2-5K"
      elif . < 10000 then "d 5-10K" elif . < 10500 then "e 10-10.5K" elif . < 20000 then "f 10.5-20K"
      elif . < 29000 then "g 20-29K" elif . < 31000 then "h 29-31K" else "i >=31K" end;
    (["band","valid calls","valid Mchars","failed calls","failed Mchars"] | @tsv),
    (group_by(.n | band)[]
     | [(.[0].n | band | .[2:]), ([.[] | select(.err | not)] | length), ([.[] | select(.err | not) | .n] | add // 0 | M),
        ([.[] | select(.err)] | length), ([.[] | select(.err) | .n] | add // 0 | M)] | @tsv)
  ' "$D/bash.json" | column -t -s $'\t'
	echo
	jq -r -L "$L" 'include "lib";
    "largest valid result: \([.[] | select(.err | not) | .n] | max) chars; largest failed result: \([.[] | select(.err) | .n] | max) chars",
    "valid results between 29,000 and 31,000 chars: \([.[] | select((.err | not) and .n >= 29000 and .n < 31000)] | length)",
    "failed results between 9,500 and 10,500 chars: \([.[] | select(.err and .n >= 9500 and .n < 10500)] | length)",
    ([.[] | select(.pers != null)] as $p
     | "persisted to a file (a preview reaches the model): \($p | length) results; preview \($p | map(.n) | add | M)M chars, full output \($p | map(.pers) | add | M)M chars, median full \($p | map(.pers) | pct(0.5) | K1)K")
  ' "$D/bash.json"
	echo
	echo "== 5b. ESTIMATE: a lower bashOutputMaxChars turns each valid inline result above it into a ~2,000-char preview"
	echo "(an upper bound: it leaves out the reads of the saved file that the preview would cause)"
	jq -r -L "$L" 'include "lib";
    (map(.n) | add) as $T
    | (["limit","valid results above","their Mchars","Mchars cut","% of Bash chars"] | @tsv),
      ([4000, 10000, 20000][] as $x
       | [.[] | select((.err | not) and .pers == null and .n > $x) | .n] as $a
       | [$x, ($a | length), ($a | add | M), ($a | map(. - 2000) | add | M), (($a | map(. - 2000) | add) / $T * 100 | round)] | @tsv)
  ' "$D/bash.json" | column -t -s $'\t'
} >"$R/5_ceiling.txt"

# column -t pads the last column with spaces
sed -i 's/[[:space:]]*$//' "$R/1_kinds.txt" "$R/2_largest.txt" "$R/4_search_read.txt" "$R/5_ceiling.txt"
cat "$R/1_kinds.txt" "$R/2_largest.txt" "$R/4_search_read.txt" "$R/5_ceiling.txt"
