## Resolved

The person agreed these answers in three rounds on 2026-12-21, after [the research on science and engineering](https://github.com/kalonji-tools/purba/issues/1667#issuecomment-7909223344).

1. **A record writes a caption for each item of its evidence.** purba's records already tie each fact to its evidence: 211 of 226 links to a copy sit in a `| fact | source |` row. What a record lacks is a caption: what the item is, and how it was made.
2. **A caption holds two sentences: what the item is, and how it was made.** The row already holds the fact that the item backs, and the origin of the file.
3. **The captions sit in a new last section, `## Evidence`, after Confirmation.** The person: "facts also link evidence, this creates conflict between legacy record template and adding new evidence based information not linked to branches. thus I believe that records template is expected to be modified". PLOS asks for the same order: "you must list captions at the end of your manuscript file" ([supporting information](https://journals.plos.org/plosone/s/supporting-information)).
4. **A fact row links the file and its lines, as today.** The row says which lines prove the fact. The caption says what the item is, and links its folder.
5. **Each item has its own folder: `docs/evidence/<record>/<item>/<file>`.** An item is one run or one research. Its files sit in its folder, whole and byte for byte, under their own names.
6. **An item is named for what it shows**, as `the-form/` or `blind-rating/`. Its content never changes, so its name does not go stale.
7. **The rule binds `main` only.** The branch of a prototype keeps any layout. The pull request of a record names the items when it copies them.
8. **A task lands the rule first, and the move follows it.** [A record captions each item of its evidence in a last section, and each item has its own folder](https://github.com/kalonji-tools/purba/issues/1669) rewrites the template, the record of the sections, the checker and the register of the evidence, and `lint:records` refuses a breach. Its pull request closes this issue too, because "[a rule somebody acts on lands in a tracked file before its issue closes](https://github.com/kalonji-tools/purba/blob/965ac569b66145ef97a912ce69f9b4571c199c78/docs/decisions/a-change-is-specified-before-it-is-built.md?plain=1#L68)".

**What comes with it.** These are not choices.

- A record that cites no copy has no Evidence section.
- `lint:records` refuses an item folder that no caption links, a caption whose folder does not exist, a record that links a copy and has no Evidence section, an Evidence section that is not last, and a copy that does not sit at `<record>/<item>/<file>`. "[A gate owns every standard a reviewer would otherwise state by hand](https://github.com/kalonji-tools/purba/blob/965ac569b66145ef97a912ce69f9b4571c199c78/docs/decisions/a-gate-owns-the-mechanical.md?plain=1#L29)." The gate passes on `main` at once, because `docs/evidence/` holds no file.
- [The record of the sections](https://github.com/kalonji-tools/purba/blob/965ac569b66145ef97a912ce69f9b4571c199c78/docs/decisions/a-record-is-rewritten-not-amended.md?plain=1#L48) says "Four sections are required, in order", and [`check-prose.rs`](https://github.com/kalonji-tools/purba/blob/965ac569b66145ef97a912ce69f9b4571c199c78/scripts/check-prose/check-prose.rs#L52-L67) holds the same list. The task rewrites both.
- [The register of the evidence](https://github.com/kalonji-tools/purba/blob/965ac569b66145ef97a912ce69f9b4571c199c78/docs/decisions/a-record-keeps-a-copy-of-the-evidence-it-cites.md?plain=1#L40-L48) loses its excerpt row, `run.py.L2054-L2080`. The person rejected a line number in a name: "line number is not the way to go since this can change with time" ([the review of the move](https://github.com/kalonji-tools/purba/pull/1665#issuecomment-7907537290)). The person then chose whole files ([review](https://github.com/kalonji-tools/purba/pull/1665#pullrequestreview-6437941311)). A link to lines in a `.md` copy reaches a heading at best, because `lint:links` refuses a line anchor there.
- The register rejected a copy of a whole folder, because "It keeps code that can run again" ([L24](https://github.com/kalonji-tools/purba/blob/965ac569b66145ef97a912ce69f9b4571c199c78/docs/decisions/a-record-keeps-a-copy-of-the-evidence-it-cites.md?plain=1#L24)). A whole copy of a cited script, as `run.py`, keeps such code too. The move holds 15 `.py` copies at `e029f7b2`. A link to a folder still copies no script.
- The move names 104 items and writes their 104 captions by hand.

**Facts.** The probe ran on `e029f7b2`, the head of [the move](https://github.com/kalonji-tools/purba/pull/1665), and on `origin/main` at `965ac569`. Its commands are below.

- The records of the move hold 226 links to a copy. 211 of them sit in 198 rows of a `| fact | source |` table. 18 of those rows also link an issue or a pull request.
- The copies form 104 items, one for each folder of a copy in each record. 27 records hold 1 item, 13 hold 2, 4 hold 3, 4 hold 4, 1 holds 5, and 2 hold 9.
- An item named after its own folder repeats a name inside its record 6 times, as `ratings`, `pytest`, `src` and `runs`.
- Flat in the folder of its record, 25 copies share 10 names.
- The 142 copies sit 0 to 7 folders below the folder of their record, under 14 top-level names. The rounds and [the research](https://github.com/kalonji-tools/purba/issues/1667) said 1 to 8, because that count held the file too.
- `main` holds no file in `docs/evidence/`.

**Considered and not taken.**

- No caption, only the row. Not taken: how an item was made is lost, and only 18 of 198 rows link an issue.
- A `README.md` in each item folder. Not taken: it is a second list beside the record, as the `SOURCES` file that [the register rejected](https://github.com/kalonji-tools/purba/blob/965ac569b66145ef97a912ce69f9b4571c199c78/docs/decisions/a-record-keeps-a-copy-of-the-evidence-it-cites.md?plain=1#L25).
- A caption that also names the commit that the item tested. Not taken: the link text already names a commit.
- The full set of the research: title, legend, backs, made by, ran on, verdict and files. Not taken: the row holds what the item backs, and the fact holds the verdict.
- A bold `**Evidence.**` lead-in under the facts of Context. Not taken: the person found that it mixes the new captions with the facts of the old template.
- The captions in Confirmation. Not taken: evidence is not a check.
- The Evidence section after Context, or before Confirmation. Not taken: after Context, it pushes the decision down. Before Confirmation, it splits the outcome from its check.
- A row links the caption, and the caption links the file. Not taken: the lines are lost, and the proof is two links away.
- Each copy under the path it had at its commit, as the move holds now. Not taken: 0 to 7 folders deep, under 14 top-level names.
- All copies flat in the folder of the record. Not taken: 10 names clash, and the files of different runs mix.
- An item named `<issue>-<what>`. Not taken: "record prose carries no issue number" ([`check-records.sh` L120-L121](https://github.com/kalonji-tools/purba/blob/965ac569b66145ef97a912ce69f9b4571c199c78/scripts/check-records.sh#L120-L121)).
- An item named after its own folder. Not taken: 6 names clash, and `ratings/` says little.
- The branch of a prototype keeps one folder for each item. Not taken: nothing checks a rule on a branch that goes.
- The move lands the rule with the copies. Not taken: one review would hold the rule, 104 folders, 104 captions and 226 links.

**Issues changed.**

- Filed [A record captions each item of its evidence in a last section, and each item has its own folder](https://github.com/kalonji-tools/purba/issues/1669). It lands the rule and the gate, and blocks the move.
- [The evidence that records cite moves to `docs/evidence/<record>/`, and each record links its copy](https://github.com/kalonji-tools/purba/issues/1657) now copies into item folders and writes a caption for each item.
- This issue stays open until the pull request of the task closes it.

<details><summary>The probe</summary>

```bash
c=e029f7b2   # the head of the move
# links to a copy, and those in a | fact | source | row
git grep -h 'evidence/' $c -- 'docs/decisions/*.md' | grep -o '](\.\./evidence/[^)]*)' | wc -l
git grep -h 'evidence/' $c -- 'docs/decisions/*.md' | grep '^|' | grep -o '](\.\./evidence/[^)]*)' | wc -l
git grep -h 'evidence/' $c -- 'docs/decisions/*.md' | grep '^|' > rows.txt; wc -l < rows.txt
grep -c -E 'github\.com/kalonji-tools/purba/(issues|pull)/[0-9]+' rows.txt
# items: one for each folder of a copy in each record
git ls-tree -r --name-only $c docs/evidence | awk -F/ '{d=""; for(i=4;i<NF;i++) d=d"/"$i; print $3"\t"(d==""?".":d)}' | sort -u > items.tsv
wc -l < items.tsv; cut -f1 items.tsv | sort | uniq -c | awk '{print $1}' | sort -n | uniq -c
# an item named after its own folder: clashes inside a record
awk -F'\t' '{n=split($2,p,"/"); print $1"\t"(n?p[n]:".")}' items.tsv | sort | uniq -d | wc -l
# flat copies: the names and the copies that clash inside a record
git ls-tree -r --name-only $c docs/evidence | awk -F/ '{print $3"/"$NF}' | sort | uniq -d | wc -l
git ls-tree -r --name-only $c docs/evidence | awk -F/ '{print $3"/"$NF}' | sort | uniq -D | wc -l
# folders between the record and the copy, and top-level names below the record
git ls-tree -r --name-only $c docs/evidence | awk -F/ '{print NF-4}' | sort -n | uniq -c
git ls-tree -r --name-only $c docs/evidence | awk -F/ '{print $4}' | sort -u | wc -l
# main holds no copy
git ls-tree -r --name-only origin/main docs/evidence | wc -l
```

</details>

Assisted-by: Claude:claude-opus-5-5
