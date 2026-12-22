## Spec

Measured on `5bd4a4c` with `shellcheck 0.11.0`, `shfmt 3.13.1` and `editorconfig-checker 3.6.1`. Every number below was run, and the runs that failed are named where they failed.

### ⚠️ Four corrections to this issue's own body

| the body says | what is true |
|---|---|
| decide between default severity and `--severity=warning` | ⚠️ **both are closed.** [A gate owns the mechanical standard](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-gate-owns-the-mechanical.md) merged after this ticket was filed and refuses a severity floor by name, citing `SC2102` as the class it drops. And `shellcheck`'s default severity **is** `style`, its lowest, so there is nothing to tighten on that axis |
| nothing about the eleven optional checks | ⚠️ **that is where the entire decision lives.** `--enable=all` finds **164** findings where the default finds 2 |
| a third option is `shellcheck` alone, since no formatter disagreement has cost anything | closed by the same record's normalising clause, which this ticket is named as the first exercise of |
| `rumdl`, `vale` and `markdownlint-cli2` are *"queued already"* on [Which tools does mise.toml name, and how does it record a tool that is refused?](https://github.com/kalonji-tools/purba/issues/113) | ⚠️ **false. That ticket names no Markdown tool at all.** All three were **refused** on [Write the decision-record linter](https://github.com/kalonji-tools/purba/issues/45), which also handed #113 the job of recording the refusal. **#113 owes three rows it does not have.** The refusal was scoped to checking MADR structure, so it does not bind a Markdown normaliser, whose subject is different |

The body's `shfmt` figures re-measure as **514 / 75** rather than 512 / 75, on `shfmt 3.13.1` against the body's 3.14.1. Not a correction; a version difference worth stating so the next reader does not chase it.

### `.shellcheckrc`, and what "every optional check" really costs

```
enable=all
```

Of the eleven optional checks, four fire:

| check | findings | what it asks for |
|---|---:|---|
| `require-variable-braces` | **128** | `$var` → `${var}` |
| `require-double-brackets` | **26** | `[ ]` → `[[ ]]` |
| `check-extra-masked-returns` | 6 | a masked exit code |
| `check-unassigned-uppercase` | 2 | `GH_REPO`, supplied by workflow `env` |
| the other seven | **0** | nothing today, and free to enable |

**The 154 mechanical findings are not hand work.** `shellcheck -f diff --enable=all` emits a 468-line patch; `patch -p1` applies it to 8 of 8 files; `bash -n` parses 8 of 8 afterwards; re-running leaves exactly the 10 findings below. The one-off repair is 210 changed lines.

⚠️ **The 25 `[ ]` → `[[ ]]` rewrites were read individually, and that is the only reason they are trusted.** Every one compares a quoted variable or uses `-ne`, `-z`, `-f`, `-t`, so none changes word-splitting. A tool cannot promise that, which is why the gate never applies these fixes itself — see Confirmation.

`enable=all` rather than the eleven named: a future `shellcheck` bump then turns the tree red instead of silently adding nothing, and [Bump the pinned nightly on a schedule, and regenerate the lockfile with it](https://github.com/kalonji-tools/purba/issues/190) is where that refusal surfaces and gets read.

### The four suppressions, each inline with its reason

| location | code | why the tool is wrong |
|---|---|---|
| `check-replayable.sh:34` | `SC2329` | `cleanup` is invoked at `:38` by `trap cleanup EXIT`; the message concedes *"or ignored if invoked indirectly"* |
| `check-replayable.sh:54` | `SC2016` | deliberate. It is a `git rebase --exec` template, and expanding it there is the bug |
| `carry-verdicts.sh:48`, `require-green.sh:20` | `SC2154` | `GH_REPO` is supplied by the workflow `env` |
| `apply-fork-contribution.sh:42`, `check-replayable.sh:55` `:88` `:93` | `SC2312` | ⚠️ **read one by one, and the first reading was wrong.** See below |

⚠️ **`SC2312` looked like a live defect and is not.** The first reading was that `check-replayable.sh` compares two empty strings and **passes a branch it should refuse** — in the check built to refuse a branch that loses content. A false pass needs *both* substitutions to fail, and the left one cannot fail once the rebase has succeeded inside that worktree; `:88`'s `HEAD^1` fails alone on a root commit, which compares unequal and lands in the honest fallback. The reachable consequence is a **misattributed refusal**, never a missed one. At `apply-fork-contribution.sh:42` a transient `gh` failure gives the applied pull request an **empty title**, and `git fetch refs/pull/$pr/head` has already proven the pull request exists.

**Six findings, zero wrong verdicts, and nobody knew which until the check ran.** That is what the check is for.

### `.editorconfig`

```ini
root = true

[*]
indent_style = space
max_line_length = 100

[*.{sh,yml,yaml,toml}]
indent_size = 2

[*.md]
max_line_length = off

[mise.lock]
max_line_length = off
```

**Two spaces, and the reason is not that the tree already indents by two** — that reason is the one the record refuses, a setting chosen where the tree passes. It is that **consistency across languages is part of legibility**, and the file a script's reader arrives from is the workflow that calls it, which **cannot** use tabs: YAML forbids them. Measured: **0 of 46 tracked files are tab-indented.** Tabs would make shell the only one.

**`[*.rs]` is deliberately absent.** Measured: `rustfmt` formatted a 4-space file clean while `.editorconfig` demanded 2, so it ignores the file; `ruff`'s documentation says the same for Python. ⚠️ **purba pins a *nightly* rustfmt that #190 now moves on a schedule, so a second copy of Rust's indent width would go red on a bump nobody chose.**

**`end_of_line`, `insert_final_newline`, `trim_trailing_whitespace` and `charset` are all dropped.** `.gitattributes`'s `* text=auto` already owns line endings, and it owns them **in the index**, which `.editorconfig` cannot do. The other two are **fixed** by `prek`'s `trailing-whitespace` and `end-of-file-fixer`, which have no knob and so cannot state a different value; adding the lines would add statements that can. `charset` has no fixer and no measured risk. ⚠️ **The cost, stated: the editor stops fixing whitespace as you type, so the commit hook rewrites the file under the author instead.**

**`[*.md] max_line_length = off`,** because a table row is **one line by Markdown's syntax** — 61 of its 474 long lines are table rows, and shortening one changes the table's content. The remaining 413 are prose, where wrapping is a judgement no tool in the roster makes. This is the same constraint-based exclusion as `indent_size`: a language's own rules make the value load-bearing, so the standard is stated per language. The tool that would own Markdown wrapping is a **normaliser**, whose subject is not MADR structure, so #45's refusal does not reach it; it belongs on #113's roster.

**`[mise.lock] max_line_length = off`** — 20 lines over 100, longest 168, generated. `Cargo.lock`'s longest is 77 and it passes, so this is load-bearing for exactly one file. Stated here and not as an `-exclude` flag, because a flag reaches only the command that carries it. ⚠️ **Downside for the record: a future generated file added to `.gitattributes` and not here silently gains a gate it will fail.**

### The 33 wraps

`max_line_length = 100` refuses 33 lines in 10 files, and **zero indentation refusals** in the whole tree.

| file | lines | | file | lines |
|---|---:|---|---|---:|
| `check-replayable.sh` | 7 | | `sign.yml` | 8 |
| `check-records.sh` | 6 | | `records.yml` | 3 |
| `apply-fork-contribution.sh` | 2 | | `prek.toml` | 2 |
| `carry-verdicts.sh` | 2 | | `tasks.toml` | 1 |
| `check-origin.sh` | 1 | | `sign-branch.sh` | 1 |

**Wrapping costs no byte of any message. Proven, not assumed:**

| construct | `\` + newline |
|---|---|
| double-quoted string — `report "…"`, `echo "…"`, `summary="…"` | ✅ **byte-identical**, proven on the real 207-character refusal |
| unquoted heredoc body — the 259-column line | ✅ **byte-identical** |
| TOML multi-line basic string — `prek.toml`'s commit-subject regex | ✅ **byte-identical**, proven by parsing both forms with `tomllib` and comparing |
| single-quoted string | ❌ the backslash and newline stay in the value |
| ANSI-C `$'…'` | ❌ same |

`shfmt` leaves every wrap alone, exit 0. The two single-quoted refusals in `check-records.sh` carry **no `$`, no backtick and no `"`**, so converting them to double quotes is byte-identical and then they wrap.

⚠️ **Two wraps carry a proof obligation rather than an answer.** `tasks.toml:40` is a mise template line inside a literal `'''…'''` string, which processes no continuation; converting it to `"""…"""` is safe only because the content holds no backslash, and **the task must be run to prove the rendered command is unchanged**. `records.yml:69` is prose inside a shell string inside a YAML block scalar, where a continuation line contributes its own leading whitespace to the value, so **the rendered `-f body=` must be compared before and after**.

### The three lines that cannot be wrapped, and their exemptions

| line | cols | why | exemption |
|---|---:|---|---|
| `check-replayable.sh:54` | 130 | single-quoted `rebase --exec` template | `# editorconfig-checker-disable-next-line` |
| `check-records.sh:32` | 122 | `$'…'` with embedded newlines | the same |
| `sign.yml:165` | 128 | ⚠️ **the same `--exec` template, second copy** | ⚠️ **step-scoped `disable` / `enable` block** |

⚠️ **The `--exec` template exists twice and a comment requires the copies stay identical** — *"Keep this command identical to the one `sign.yml` runs, `--exec` included."* A limit binding only one copy would make that requirement unenforceable, so both are exempted with the same reason written at both locations.

⚠️ **The YAML exemption is wider than one line, and the mechanism forced it.** Measured: `disable-line` does not work at all for length, because it applies to the line it sits on; `disable-next-line` works in `.sh` but **not inside a YAML block scalar**; only a column-0 `disable` / `enable` block works in `.yml`, and a column-0 comment cannot sit inside a block scalar. So the exemption covers the whole step. [Move the shell out of the workflow files, where a tool can read it](https://github.com/kalonji-tools/purba/issues/108) removes the need, because the directive works once that shell is a script.

### The record rewrite

`a-gate-owns-the-mechanical.md` is rewritten, not amended, and the rewrite is **owed rather than optional**: its Confirmation currently reads *"The normalising clause has no application in the tree"* and names this ticket as *"its first exercise"* that *"waits on this record"*. Both sentences become false when this lands, and [a decision record is rewritten, not amended](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-record-is-rewritten-not-amended.md) states the obligation in its own downside.

Three changes:

1. **The normalising clause gains its basis.** A normaliser's style is chosen for the **human who reads the code**, because a machine reads any syntactically valid style. Consistency across languages is part of that legibility, and a language whose own rules make a different value load-bearing is stated separately, with the constraint as the reason.
2. **The unconfigured list stands unchanged** — `cargo fmt` and `typos` still deviate in nothing. `shfmt` does deviate, so it is configured, and `.editorconfig` is named as the location every tool and editor reads.
3. **The Confirmation's ⚠️ paragraph is replaced by this exercise as measured**, green and red.

⚠️ **Two gaps found while reading the linter that enforces records, both belonging in the downside.** The unwired-gate check reads only the `## Confirmation` section, so the same promise written in `Decision Outcome` escapes it. And it matches a **phrase** — `not wired|not written yet|does not exist yet|by hand|\| *no *\|` — so wording around the phrase satisfies it without changing the condition.

### Confirmation

Every gate run green **and** red, because a check that passes on a clean tree and refuses nothing is a suggestion.

| gate | green | red |
|---|---|---|
| `shellcheck` | exit 0 on the repaired tree at `enable=all` | 164 findings before the repair, and each suppression removed in turn must restore its finding |
| `shfmt` | exit 0 after the reformat | ⚠️ **a reinstated 4-space block must refuse**, not merely pass because the tree is already green |
| `editorconfig-checker` | **0 errors** on indentation today, across every language | measured: demand tabs in shell → **49 errors**; 100 columns in shell → **19**; 100 columns tree-wide → **522** |

### Commit grouping

Five commits, after [ci: move the nightly on a schedule](https://github.com/kalonji-tools/purba/pull/192) merges. The tree is green at every one, and the mechanical work lands ahead of the decision so a reader can read the record alone.

1. `style: put braces and double brackets where shellcheck asks (#186)` — the 210-line machine patch, with the 25 bracket rewrites read
2. `style: indent every script by two, as shfmt writes it (#186)` — the 75-line reformat, and ⚠️ the *"Never widen this list"* comment in `carry-verdicts.sh` rewritten, because the formatter splits the compact `case` arms under every style and `# shfmt:ignore` is a measured no-op
3. `style: wrap every line past a hundred columns (#186)` — the 33 wraps and the 3 exemptions
4. `chore: name the shell gates in the roster and the hooks (#186)` — `.shellcheckrc`, `.editorconfig`, two `prek` hooks, three roster entries
5. `docs(decisions): record that a normaliser serves the reader (#186)` — the rewrite

⚠️ **This pull request carries the gate and the record that governs it. [May one pull request carry more than one decision?](https://github.com/kalonji-tools/purba/issues/116) is open and this is its shape** — the assumption is that a gate and the record stating its basis are one decision arriving in two locations. The pull request body names the assumption rather than resolving it.

### Out of scope

- **The shell inside five workflow files.** `shellcheck` and `shfmt` never see it; `actionlint` is what would. [#108](https://github.com/kalonji-tools/purba/issues/108) owns moving it, and 10 of the 11 YAML wraps here are that shell.
- **A Markdown normaliser.** Its subject is Markdown, not MADR structure, so #45's refusal does not reach it. It is a roster question for [#113](https://github.com/kalonji-tools/purba/issues/113), which already owes three refusal rows from #45's handover.
- **The form and address of a refusal message.** [What belongs in a refusal a purba check writes?](https://github.com/kalonji-tools/purba/issues/177) owns it. Wrapping changes where a source line breaks and not one byte of what a contributor reads, so nothing here pre-empts it.
- **The corpus that this ticket's numbers will not cover.** #192 adds two scripts, 189 lines and 66 further `enable=all` findings in the same shape. They are repaired by the same command in the same pull request, after it merges.

Assisted-by: Claude:claude-opus-5
