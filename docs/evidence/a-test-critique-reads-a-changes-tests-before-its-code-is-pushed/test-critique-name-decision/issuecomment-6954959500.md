## Resolved

The review of a change's tests is called a **test critique**.
Its steps go in `docs/agents/test-critique.md`.

### 1. The term in `CONTEXT.md`

```markdown
### Test critique

A read of a change's tests, by a context that did not write them, before the code is pushed. It looks for a behaviour that no test checks, a repeat, a test in the wrong [layer](#layer), and a test that fails for the wrong reason. It leaves its findings as a comment on the [pull request](#pull-request).
```

The entry follows the shape of [Post pass L197](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/CONTEXT.md?plain=1#L197): a read, when it happens, and the comment it leaves.
It says "before the code is pushed", not "while the red run waits": [Run L275-L277](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/CONTEXT.md?plain=1#L275-L277) is one start of purba, not a run of CI.
For the same reason it writes "a behaviour that no test checks", not "a missing case": a [Case](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/CONTEXT.md?plain=1#L45-L47) is one call of a test.
The term Layer is the one that [What does an agent judge in a change's tests while its red run waits, and in which layers?](https://github.com/kalonji-tools/purba/issues/1059#issuecomment-6954555526) adds.

### 2. The words it avoids

The entry has no `_Avoid_` line.
The new record of that answer says it in prose: it calls the critique a test critique, never a review, a pass or a run.

### 3. The filename

`docs/agents/test-critique.md`: the term in kebab case, as `docs/agents/post-pass.md` is for the post pass.

### Facts this answer rests on

| fact | source |
|---|---|
| "pass" already names a test that passes, and the post pass | [the question of this issue](https://github.com/kalonji-tools/purba/issues/1062), [`CONTEXT.md` L195](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/CONTEXT.md?plain=1#L195) |
| "review" names the reviewer's rounds | [`AGENTS.md` L39](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/AGENTS.md?plain=1#L39), [L43](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/AGENTS.md?plain=1#L43) |
| a gate rewrites each word an `_Avoid_` line names, in every tracked text file | [the glossary stays open, and a gate rewrites each word it avoids L33-L36](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/docs/decisions/the-glossary-stays-open-and-a-gate-rewrites-each-word-it-avoids.md?plain=1#L33-L36) |
| 102 lines of Markdown use "review", and none uses "critique" | probe below |
| the post pass's steps are in `docs/agents/post-pass.md` | [the tree](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/docs/agents/post-pass.md) |

Probe, run on 2026-11-17. It counts the lines of tracked Markdown that hold each word, case-insensitive and as a whole word:

```
$ git grep -c -i -w review ee8ac2725ae76f8ca233c4e926be03332b577770 -- '*.md' | awk -F: '{s+=$NF} END{print s}'
102
$ git grep -c -i -w -E 'critique|critiques' ee8ac2725ae76f8ca233c4e926be03332b577770 -- '*.md' | wc -l
0
```

### Rejected

- **A name with "pass", such as "pre pass".** It pairs with the post pass, but gives "pass" a third sense.
- **An `_Avoid_` line for "review".** The gate would rewrite all 102 lines, and "review" there means the reviewer's.
- **"While the red run waits" in the entry.** Its "run" reads as the term Run.

### Not decided here

- The map's four lines of "Not yet specified" stay as they are. This answer graduates none.

Assisted-by: Claude:claude-opus-5-5
