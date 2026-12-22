## Resolved

No build task adds the table to the 60 records without one.
A record gets a row for each fact that a change writes into it, when that change rewrites the record.
The sources of Cockburn's and Meszaros's concepts wait for the change that rewrites their terms.

### 1. When an old record gets its table

- **A change that rewrites a record adds a row for each fact it writes.** The other facts of that record get no row yet.
- **The table grows one change at a time.** An old record can hold a partial table, and a fact with no row predates the rule.
- **A change that writes no fact owes no row.** A label such as `Area:`, or the bold sentence of a Decision Outcome, is not a fact.

### 2. Which lines owe a row

- **Every line of the diff that states a fact owes a row,** even when the change only rewords it. A reviewer can read this from the diff, and need not judge whether the meaning moved.

### 3. A fact whose source is lost

- **The writer traces the frozen fact to where it was measured,** with `git log -S` on the number, then the pull request, then its issue. The row links that source.
- **When nothing is found, the row says `unmeasured`,** the word of the claim rule.
- **The writer never re-probes and replaces the number.** [The template, L25](https://github.com/kalonji-tools/purba/blob/3bbcbc0fa0ce89a6d400fcc9822b4581c2d6b408/docs/decisions/.template.md?plain=1#L25) says that the decision freezes a number that justified it.

### 4. Cockburn and Meszaros

- **Walking skeleton and stand-in are terms of `CONTEXT.md`, and no record adopts either one.** [Where does a writer cite the primary source of a concept that purba borrows?](https://github.com/kalonji-tools/purba/issues/1054#issuecomment-6953665506) puts the source of such a concept in the spec of the change that adds or rewrites its term.
- **No build task adds the two sources now.** The next change that rewrites either term cites its source in its spec.

### 5. Which record holds the rule

- **One more sentence in the claim record,** in the section about its `| fact | source |` table. Draft: "A record written before this rule gets a row for each fact that a change writes into it. Trace a fact whose source is lost to where it was measured, or write `unmeasured`."
- **No new line in `AGENTS.md`.** Its lines of the claim rule already make each writer link what decides a claim.

### Facts this answer rests on

| fact | source |
|---|---|
| 119 records, 59 with a `\| fact \| source \|` table, 60 without | the probe below |
| 52 of the 60 hold another kind of table, and 33 link a source in their prose | the same |
| three earlier changes rewrote 50, 49 and 19 of the 60 records | the same |
| no record cites Cockburn or Meszaros, and `CONTEXT.md` holds the terms Walking skeleton and Stand-in | the same |
| a record is rewritten, never amended | [A decision record is rewritten, not amended](https://github.com/kalonji-tools/purba/blob/3bbcbc0fa0ce89a6d400fcc9822b4581c2d6b408/docs/decisions/a-record-is-rewritten-not-amended.md) |
| the decision freezes a number that justified it | [the template, L25](https://github.com/kalonji-tools/purba/blob/3bbcbc0fa0ce89a6d400fcc9822b4581c2d6b408/docs/decisions/.template.md?plain=1#L25) |

<details><summary>Probe, on <code>main</code> at <code>3bbcbc0f</code></summary>

```console
$ git ls-tree --name-only 3bbcbc0f docs/decisions/ | grep -E '/[^.][^/]*\.md$' | wc -l
119
$ git grep -liE '^\| *fact *\| *source' 3bbcbc0f -- 'docs/decisions/*.md' | grep -v '/\.' | wc -l
59
```

Of the 60 records outside the second list, 52 hold a line that starts with `|`, and 33 hold a `](http` link.
`git log --since=2026-10-17` over those 60 counts the commits that touched each one. The top three commits touched 50, 49 and 19 of them.

```console
$ git grep -c -i -E 'cockburn|meszaros' 3bbcbc0f -- .
(no output, exit 1)
$ git show 3bbcbc0f:CONTEXT.md | grep -nE '^### (Stand-in|Walking skeleton)'
287:### Stand-in
339:### Walking skeleton
```

The first `grep` for a table matches only the header `| fact | source`, in any case. A table under another header is not counted.

</details>

### Rejected

- **One build task adds the table to all 60 records now.** The sources of old frozen facts are hard to find, and a sweep invites guessed links.
- **The whole table at a record's next rewrite.** A change that touches 49 records would owe 49 tables, and a small edit grows large.
- **A row only for a fact whose meaning changes.** The writer must judge meaning, and a reviewer cannot read it from the diff.
- **A row for every fact in an edited section.** A small edit grows large.
- **Re-probe a lost fact and write today's number.** It breaks the freeze of the template.
- **Forbid editing a fact with no source.** It blocks rewrites, and no one can check it.
- **Add the Cockburn and Meszaros rows to the records that use the two terms.** Neither record adopts the concept.
- **Audit all 84 terms of `CONTEXT.md` for borrowed concepts.** It is a new research ticket beyond the two known gaps.
- **A line in `AGENTS.md`.** The claim rule's lines already cover it.

Assisted-by: Claude:claude-opus-5-5
