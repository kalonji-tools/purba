## Spec

**prek hands the typos hook text files alone, and the record says so.**
Files: `prek.toml`, `docs/decisions/a-gate-owns-the-mechanical.md`

### The hook

`prek.toml` gives the `typos` hook one line, and its comment one sentence:

```toml
# `CHANGELOG.md` is generated, and only its generator writes to it.
# typos reads a binary file as text when it is named, so prek names text files alone.
#
#   the decision:  docs/decisions/a-gate-owns-the-mechanical.md
[[repos.hooks]]
id = "typos"
name = "typos --write-changes"
language = "system"
entry = "mise x -- typos --write-changes"
exclude = '^CHANGELOG\.md$'
types = ["text"]
stages = ["pre-commit"]
```

typos stays at its defaults. The filter is prek's, beside the `exclude` that already chooses which files typos gets.

### What it does

prek 0.5.3 and typos-cli 1.50.2 from `.config/mise.toml`. The first table is `prek run typos --files` on three staged files: `a.tar` (a 133,120-byte tar of text that holds `asend`), `c.sh` holding `recieve`, and `c.md` holding `ticket`. The second is `prek run typos --all-files` on the `research/pr-agent` branch at `58ed83f`, which tracks such a tar.

| hook | `a.tar` | `c.sh` | `c.md` |
|---|---|---|---|
| today | rewritten, and `tar -tf` fails | `receive` | `issue` |
| with `types = ["text"]` | byte for byte as staged | `receive` | `issue` |

| hook | `--all-files` |
|---|---|
| today | Failed, `research/pr-agent-evidence.tar` modified |
| with `types = ["text"]` | Passed |

With `types = ["text"]`, the hook passes on the 228 files that `main` tracks at `02bb280`, which are all text.

### The record

- **The Decision Outcome's sentence narrows to text files.** It is yours, and I draft it: "`typos` writes in every text file except a generated one." [typos never reads a Cargo.toml or pyproject.toml](https://github.com/kalonji-tools/purba/issues/738) rewrites the same sentence, so the second of the two to land rewrites the first one's text.
- **The typos table in Confirmation gains one row:**

  | gate | green | red |
  |---|---|---|
  | its `types = ["text"]` | a staged tar holding `asend` stays byte for byte as staged | with the line removed, `typos` rewrites the tar, and `tar -tf` fails |

- **No Downside changes.** The fix removes the cost, so there is no cost left to name.

The commit that rewrites the record says what was wrong: the sentence claimed every file, and the hook rewrote a binary one.

### What was rejected

| option | weighed in | why it was rejected |
|---|---|---|
| name the cost in the Downside, and change no hook | the Task of this issue | a binary file that holds such a word could never pass `Quality`, and the only fix on offer corrupts it |
| `typos --no-binary` | the evidence of this issue | typos ignores it for a path it is given: the diff is the same |
| `typos --write-changes --force-exclude` | the evidence of this issue, and this spec | it gives the same results as `types` in both tables above. It is a second deviation from typos' defaults, which [the Decision Outcome](https://github.com/kalonji-tools/purba/blob/02bb280/docs/decisions/a-gate-owns-the-mechanical.md?plain=1#L52) would have to name beside the glossary's words. |

Assisted-by: Claude:claude-opus-5-5
