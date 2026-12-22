## Question

What does the register of [A record keeps a copy of the evidence it cites](https://github.com/kalonji-tools/purba/blob/dfe8fd78/docs/decisions/a-record-keeps-a-copy-of-the-evidence-it-cites.md#decision-outcome) say about a post pass that a record cites?

## Why it is asked

[The person's review on the copy task for batch 1](https://github.com/kalonji-tools/purba/pull/1714#pullrequestreview-6451044039) says: "post pass is not important enough to outlive pr, it only covers pre review steps to reduce burden for the reviewer". The register asks for a copy of each comment that holds a fact a record cites ([L78 at `dfe8fd78`](https://github.com/kalonji-tools/purba/blob/dfe8fd78/docs/decisions/a-record-keeps-a-copy-of-the-evidence-it-cites.md?plain=1#L78)), and names no post pass.

That pull request already acts on an answer, at one row. Row L10 of the record of a blind rating rested on a `git grep` inside a post pass. The command gives the same two lines at `dacb290c` today, so the row shows it and links no copy of the pass. [A change is specified before it is built](https://github.com/kalonji-tools/purba/blob/dfe8fd78/docs/decisions/a-change-is-specified-before-it-is-built.md?plain=1#L68) asks that a rule somebody acts on land in a tracked file before its issue closes.

## Facts

On `main` at `dfe8fd78`, records link 465 times to 240 comments. 4 of the comments are post passes, and 5 links reach them. No post pass sits in `docs/evidence`. The six copy tasks would make 288 copies of comments, 2,625,910 bytes, because a comment that two records cite gets a copy in each. The post passes are 5 of those copies, 179,318 bytes.

| record:line | copy task | what the line takes from the post pass | another source that decides it |
|---|---|---|---|
| `a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md` L10 | 1 | a `git grep` at `dacb290c` | the command, at that commit |
| `a-test-that-a-finding-asks-for-may-pass-before-the-code.md` L20 | 3 | the pass's own judgement 3 | none: the fact is what the pass did |
| `purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md` L25 | 5 | the pass's judgement that no rating scored a rule | none: L34 of the record of a blind rating asks for a rating, and does not say that none ran |
| `execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md` L61 | 5 | a run on the wheel of `fd147570` | none: the output is only in the pass |
| `purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md` L196 | 5 | the same run | none |

Six other comments name a post pass and are no post pass. Four are probes that an agent posted for a post pass, with their own command and output (9 links). Two are posts of a resolution whose first line marks a breach of a post pass (8 links).

## The answer that the session of 2026-12-22 agreed to land

A post pass helps the review of its pull request. Where a line at a commit, or a command at a fixed commit, decides the fact that a record takes from a post pass, the record shows that, and links no copy of the pass. Where the pass holds the only evidence, as the output of a run or the pass's own judgement, the record links a copy of it, as of any comment.

So the register gains this rule, and the copy tasks for batches 3 and 5 copy each of their four post passes.

## How it was measured

The script reads each record at `origin/main`, fetches each comment that a record links, and sorts it by its first heading. Run on 2026-12-22.

<details><summary>The script</summary>

```bash
#!/usr/bin/env bash
# Which GitHub comments that records cite are post passes, and in which copy batch each sits.
# Out: links.tsv (batch record line kind id text), kinds.tsv (id kind firstline bytes), summary on stdout.
set -euo pipefail
REV=${REV:-origin/main}
R=/home/snregales/Projects/kalonji-tools/purba
W=/tmp/1706/pp-study
mkdir -p "$W/c"
cd "$R"

batch() { # record file name -> copy batch 1..6
  local f=$1
  if [[ $f < a-failed-expectation ]]; then echo 1
  elif [[ $f < a-required-check ]]; then echo 2
  elif [[ $f < a-tuple-assert ]]; then echo 3
  elif [[ $f < execution-refuses-an- ]]; then echo 4
  elif [[ $f < purba-ends-each- ]]; then echo 5
  else echo 6; fi
}

# 1. every link to a comment, review comment or review, in every record at REV
: > "$W/links.tsv"
while IFS= read -r path; do
  f=${path##*/}
  [[ $f == .template.md ]] && continue
  b=$(batch "$f")
  git show "$REV:$path" | awk -v b="$b" -v f="$f" '
    {
      s = $0
      while (match(s, /\[[^]]*\]\(https:\/\/github\.com\/kalonji-tools\/purba\/(issues|pull)\/[0-9]+#(issuecomment-|discussion_r|pullrequestreview-)[0-9]+\)/)) {
        m = substr(s, RSTART, RLENGTH); s = substr(s, RSTART + RLENGTH)
        text = m; sub(/\]\(.*/, "", text); sub(/^\[/, "", text)
        n = m; sub(/.*\/(issues|pull)\//, "", n); sub(/#.*/, "", n)
        id = m; sub(/.*#/, "", id); sub(/\)$/, "", id)
        printf "%s\t%s\t%d\t%s\t%s\t%s\n", b, f, NR, n, id, text
      }
    }' >> "$W/links.tsv"
done < <(git ls-tree --name-only "$REV" docs/decisions/ | grep '\.md$')

# 2. fetch each body once
cut -f4,5 "$W/links.tsv" | sort -u > "$W/ids.tsv"
while IFS=$'\t' read -r n id; do
  out="$W/c/$id.md"
  [ -s "$out" ] && continue
  case $id in
    issuecomment-*) gh api "repos/kalonji-tools/purba/issues/comments/${id#issuecomment-}" --jq .body > "$out" 2>/dev/null || echo "FETCH-FAILED" > "$out" ;;
    discussion_r*) gh api "repos/kalonji-tools/purba/pulls/comments/${id#discussion_r}" --jq .body > "$out" 2>/dev/null || echo "FETCH-FAILED" > "$out" ;;
    pullrequestreview-*) gh api "repos/kalonji-tools/purba/pulls/$n/reviews/${id#pullrequestreview-}" --jq .body > "$out" 2>/dev/null || echo "FETCH-FAILED" > "$out" ;;
  esac
done < "$W/ids.tsv"

# 3. classify by the first heading (or first line) of the body
: > "$W/kinds.tsv"
while IFS=$'\t' read -r n id; do
  out="$W/c/$id.md"
  head=$(grep -m1 -E '^#{1,4} ' "$out" || true)
  first=$(grep -m1 -v -E '^\s*$' "$out" || true)
  kind=other
  if grep -q -i -E '^#{1,4} (Post pass|Pass) [0-9]' <<<"$head"; then kind=post-pass
  elif grep -q -i -E 'post pass' <<<"$head"; then kind=made-for-a-post-pass
  elif grep -q -i -E '^> .*(Breach|Superseded).*post pass' <<<"$first"; then kind=marked-by-a-post-pass
  fi
  printf '%s\t%s\t%s\t%s\n' "$id" "$kind" "$(wc -c < "$out")" "${head:0:90}" >> "$W/kinds.tsv"
done < "$W/ids.tsv"

echo "rev $(git rev-parse --short "$REV")"
echo "links: $(wc -l < "$W/links.tsv"), distinct comments: $(wc -l < "$W/ids.tsv"), failed fetches: $(grep -l -x FETCH-FAILED "$W"/c/*.md 2>/dev/null | wc -l)"
echo "== distinct comments by kind"
cut -f2 "$W/kinds.tsv" | sort | uniq -c
echo "== links by batch and kind"
awk -F'\t' 'FNR==NR{k[$1]=$2; next} {c[$1" "k[$5]]++} END{for (x in c) print x, c[x]}' "$W/kinds.tsv" "$W/links.tsv" | sort
```

The copies of each batch, from its output files:

```bash
# Copies per batch: one per (record, comment) pair, with its bytes, and the post-pass share.
awk -F'\t' 'FNR==NR{k[$1]=$2; b[$1]=$3; next} {key=$2 SUBSEP $5; if (!(key in seen)) {seen[key]=1; n[$1]++; t[$1]+=b[$5]; if (k[$5]=="post-pass") {pn[$1]++; pb[$1]+=b[$5]}}} END{for (i=1;i<=6;i++) {printf "batch %d: %3d copies %8d B | post-pass copies %d, %6d B\n", i, n[i], t[i], pn[i], pb[i]; N+=n[i]; T+=t[i]; PN+=pn[i]; PB+=pb[i]} printf "all:     %3d copies %8d B | post-pass copies %d, %6d B\n", N, T, PN, PB}' kinds.tsv links.tsv
```

</details>

<details><summary>The output of both</summary>

```text
rev dfe8fd78
links: 465, distinct comments: 240, failed fetches: 0
== distinct comments by kind
      4 made-for-a-post-pass
      2 marked-by-a-post-pass
    230 other
      4 post-pass
== links by batch and kind
1 made-for-a-post-pass 2
1 marked-by-a-post-pass 3
1 other 73
1 post-pass 1
2 other 106
3 marked-by-a-post-pass 1
3 other 72
3 post-pass 1
4 marked-by-a-post-pass 1
4 other 51
5 made-for-a-post-pass 7
5 marked-by-a-post-pass 3
5 other 71
5 post-pass 3
6 other 70

batch 1:  50 copies   512367 B | post-pass copies 1,  10224 B
batch 2:  83 copies   649335 B | post-pass copies 0,      0 B
batch 3:  47 copies   381048 B | post-pass copies 1,  28639 B
batch 4:  27 copies   169871 B | post-pass copies 0,      0 B
batch 5:  43 copies   613557 B | post-pass copies 3, 140455 B
batch 6:  38 copies   299732 B | post-pass copies 0,      0 B
all:     288 copies  2625910 B | post-pass copies 5, 179318 B
```

</details>

Assisted-by: Claude:claude-opus-5-5
