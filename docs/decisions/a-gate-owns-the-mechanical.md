# A gate owns the mechanical standard

## Context and Problem Statement

purba welcomes a contribution written by an agent.
Nobody can assume a contributor read a convention, and a reviewer who states one by hand states it again next time.

So a convention no tool enforces is not a convention.
It is a review comment, rewritten forever, by the reader whose attention is scarcest.
That reader's work is a judgement of whether a change solves its problem, and everything mechanical competes with it.

[purba is always strict](purba-is-always-strict.md#decision-outcome) answers the product half: purba is strict for the suites it runs, and no switch turns that off.
[What does always-strict mean, and which checks can exist under it?](https://github.com/kalonji-tools/purba/issues/32) drew the line this record needs: a defensible house rule for purba's own tests is a strong claim to make about someone else's.
This record answers the house half, which nothing answered: how purba configures the tools that read purba.

## Considered Options

purba weighed each option below against the published configuration of eighteen projects and against its own tree.

- **The tool's default severity.** Sixteen of the eighteen run their linter at its default, and four enable more. Its fault is that it is not the strictest available, not that it is unusual.
- **A severity chosen where the tree is already clean.** One of the eighteen documents the practice, and its reason is a backlog too large to repair now. purba's was four findings against nineteen lines of Rust. ⚠️ **The practice also fails on its own terms.** A floor at `warning` keeps `SC1090`, which is merely noisy, and drops `SC2102`, which is the class that put an unquoted glob into a workflow.

## Decision Outcome

**Reach:** [unpublished comment](../../CONTEXT.md#unpublished-comment) `/Cargo.toml` `/.cargo/config.toml` `crates/*/Cargo.toml` `/pyproject.toml` `/.cargo/deny.toml` `/prek.toml` `/.config/tasks.toml` `/.editorconfig` `/.shellcheckrc` `/.gitattributes` `.github/workflows/*.yml` `rustfmt.toml` `.rustfmt.toml` `clippy.toml` `.clippy.toml` `typos.toml` `_typos.toml` `.typos.toml` `/.config/mise.toml` `*.rs` `*.sh` `*.bats` `*.bash`

**Area:** tooling

**A gate owns every standard a reviewer would otherwise state by hand.**
The rule takes two clauses, because a formatter has no severity to set.

A tool that detects runs at the strictest setting it offers, with every optional check enabled.
A check is dropped only where it is named together with the reason it is dropped, at the location a reader meets the code.

A tool that normalises has one location for its style, and tolerates no deviation from it.
[A normaliser's style is chosen for the reader of the code](a-normalisers-style-is-chosen-for-the-human-who-reads-the-code.md) says which style.

**A standard nothing can fix is still stated, and then it is only checked.**
Line length is that standard, because no formatter wraps a line.
Where a fixer exists it writes, and a checker is not put in its place.
`shellcheck` only checks, because one of its fixes changes behaviour.

`typos` writes in every text file except a generated one and [a copy of a record's evidence](a-record-keeps-a-copy-of-the-evidence-it-cites.md#decision-outcome).
It never checks a `Cargo.toml` or `pyproject.toml`.
The Downside below names what that costs.

[A standard a gate cannot decide does not become a gate](a-standard-a-gate-cannot-decide-does-not-become-a-gate.md) holds the converse.

⚠️ **A setting chosen because the tree already passes there is refused.**
It reports the tree's current state as though that were the standard, and the two are indistinguishable afterwards.

**A configuration file is owed only where purba deviates from a tool's default.**
[purba carries no tool manager beside mise, and no compiler of its own](purba-carries-no-tool-manager-beside-mise-and-no-compiler-of-its-own.md) pins each one, so an accepted default already has a single location: the pinned tool.
Writing a default into a file makes a second copy, and that copy drifts silently.
Absence is ambiguous, so this record names each deviation: `cargo fmt` has none, and `typos` has only [the words the glossary avoids](the-glossary-stays-open-and-a-gate-rewrites-each-word-it-avoids.md) and [the commit in the text of a link to a copy](a-record-keeps-a-copy-of-the-evidence-it-cites.md#decision-outcome).
`shfmt` does deviate, so the style is written down, and `.editorconfig` is where it lives because `shfmt` and every editor both read it.
⚠️ **A style flag would take that away:** `shfmt` ignores `.editorconfig` the moment one is passed, so the hook passes none.

Where an owed file lives is a standard no gate holds, and [configuration takes the first location its tool reads](configuration-takes-the-first-location-its-tool-reads.md) says why.

Every lint level of purba's crates lives in the root `Cargo.toml`, which a task, a bare `cargo clippy` and an editor all read.
A cargo script carries its own, in the manifest inside it.
`.cargo/config.toml` turns each warning into a refusal.
A task, a bare `cargo clippy` and an editor read it too.
A flag on a command line reaches only that command, so `.config/tasks.toml` carries a lint flag only where its tool reads no file for it.
`lint:pins` passes `--verify-comment`, because pinact reads no setting for that check.

`.cargo/clippy.toml` sets `warn-on-all-wildcard-imports`, because clippy's `wildcard_imports` exempts a prelude without it.

**Downside:**

- **The strictest setting of a tool purba does not use is not derivable from this record.** Every adoption costs its own measurement.
- **No gate refuses a glob import in a test target.** Clippy's `wildcard_imports` skips a test crate, and no setting changes that. The reviewer checks it.
- **`typos` rewrites a misspelling made on purpose, in code as well as in Markdown.** A test that misspells a name to prove the refusal holds one. The commit stops, so the writer sees each rewrite in the diff. To keep one, a writer adds an entry to `[tool.typos]` in `pyproject.toml`.
- **`typos` never checks a `Cargo.toml` or `pyproject.toml`.** It skips each file named like its own configuration, because such a file may hold the words it rewrites. A misspelling in their comments stays, and a reviewer reads for it.
- **An exclusion is somewhere a later contributor can widen quietly.** The reason above it is the only thing that makes widening visible.
- **An exclusion is not always as narrow as its line.**
  Inside a YAML block scalar none can be. An indented one is posted as part of whatever the block writes, and one at the first column ends the block.
  The tree holds no such exclusion, because the shell that needed one moved into a file where a line-scoped directive works.
- ⚠️ **What is generated is named in files that cannot see each other.**
  `.gitattributes` marks it for review, the style file excludes it from the standard, and `prek.toml` excludes one that `typos` would otherwise read. A generated file added to one and not the others gains a check it will fail, or a fix nobody wrote.

## Confirmation

Each gate is run green and red, because a check that passes on a clean tree and refuses nothing is a suggestion.

| gate | what it refuses |
|---|---|
| `clippy` | `cargo clippy --all-targets`, with no flag on the command line: a `pub fn` returning a value draws `must_use_candidate`, and the exit is non-zero |
| `rustdoc` | a broken intra-doc link in the crate-level block draws `unresolved link`, and the exit is non-zero |
| `cargo` | re-declaring a crate nothing calls draws `unused dependency`, which `-D warnings` never reached |

The normalising clause was exercised on purba's shell against the pinned tools, measured in [Should shellcheck and shfmt gate purba's shell, and at what severity and style?](https://github.com/kalonji-tools/purba/issues/186).
The spec of those gates is in [issuecomment-5855778342.md L132-L138](../evidence/a-gate-owns-the-mechanical/shell-gate-spec/issuecomment-5855778342.md).

| gate | green | red |
|---|---|---|
| `shellcheck` at `enable=all` | the repaired tree reports nothing | a bare `$var` reinstated anywhere draws `SC2250` while `.shellcheckrc` is present, and nothing without it. Each suppression removed restores its own finding |
| `shfmt` reading `.editorconfig` | the tree needs no rewrite | a style demanding tabs rewrites every shell script |
| `editorconfig-checker` | the tree reports nothing | each exclusion removed restores the refusal of the line it covers, and a style demanding tabs draws seventy-two ([issuecomment-5858805629.md L55](../evidence/a-gate-owns-the-mechanical/shell-gate-report/issuecomment-5858805629.md)) |

⚠️ **One of the linter's own fixes was measured changing behaviour**, which is why `shfmt` alone writes the shell.
`[[ ]]` evaluates `5+5` arithmetically where `[` refuses a value that is not an integer.
A guard on an issue number would then stop refusing one.

`typos` ran green and red through purba's own hooks, in [Let typos write its fix in every file except a generated one](https://github.com/kalonji-tools/purba/issues/251), and its `types = ["text"]` in [The typos hook corrupts a binary file, and the record names no such cost](https://github.com/kalonji-tools/purba/issues/737).
The checks that the first issue sets are in [issue-251.md L30-L34](../evidence/a-gate-owns-the-mechanical/typos-write-task/issue-251.md). The spec on the second measures the hook, in [issuecomment-6563322864.md L29-L39](../evidence/a-gate-owns-the-mechanical/typos-binary-spec/issuecomment-6563322864.md).

| gate | green | red |
|---|---|---|
| `typos --write-changes` | the tree needs no rewrite | it rewrites a misspelling in a `.md` or a `.sh` file and stops the commit |
| its exclusion of `CHANGELOG.md` | a misspelling in `CHANGELOG.md` stays as written | with the exclusion removed, `typos` rewrites it |
| its `types = ["text"]` | a staged tar holding a misspelling stays byte for byte as staged | with the line removed, `typos` writes its fix into the tar |

`Cargo.lock` and `.config/mise.lock` need no exclusion.
By default `typos` sets `check-file = false` for its `lock` file type.
A misspelling in either stayed as written.
A file named like the configuration of `typos` needs no exclusion either.
A misspelling planted in `Cargo.toml` stayed as written, and `typos` found it in the same bytes saved as `other.toml`, in [typos never reads a Cargo.toml or pyproject.toml, and the record says it writes in every file but a generated one](https://github.com/kalonji-tools/purba/issues/738).
The run is in [issue-738.md L47](../evidence/a-gate-owns-the-mechanical/typos-toml-defect/issue-738.md).

Where a hand edit fixed a real typo, `typos` wrote the same fix in 57 of 60 lines.
⚠️ **Some of its fixes in code change behaviour.**
On three trees that already spell-check, each of its 19 rewrites in code files was wrong.
Twelve of them renamed a name that a test misspells on purpose.

`[tool.typos]` in `pyproject.toml` ran green and red through the same hook.

| gate | green | red |
|---|---|---|
| `typos` reading `[tool.typos]` | the tree needs no rewrite | a planted `ticket` becomes `issue` and a planted `tickets` becomes `issues`, and the commit stops |
| the `extend-ignore-re` patterns of the glossary | the `_Avoid_` line and a `ticket` quoted in a code span stay as written | with the patterns removed, `typos` rewrites every mention, and `CONTEXT.md` reads `_Avoid_: issue` |

`cargo fmt` ran green and red through the same hooks, in [Let the Rust format hook write its fix](https://github.com/kalonji-tools/purba/issues/252).
The checks that the issue set are in [issue-252.md L15-L18](../evidence/a-gate-owns-the-mechanical/rust-format-task/issue-252.md).

| gate | green | red |
|---|---|---|
| `cargo fmt` | the tree needs no rewrite | it formats a misformatted `.rs` file and stops the commit |

`lint:rust` and `lint:shell` refuse unformatted code, because CI cannot write.

`lint:cargo-scripts` and the hook that formats a cargo script ran green and red on `scripts/check-prose/check-prose.rs`.

| gate | green | red |
|---|---|---|
| `lint:cargo-scripts` | the tree reports nothing | a planted unused variable exits 1, and a misformatted line exits 123 |
| the `rustfmt-cargo-scripts` hook | the tree needs no rewrite | it formats a misformatted cargo script and stops the commit |

## Evidence

- **[shell-gate-spec](../evidence/a-gate-owns-the-mechanical/shell-gate-spec/).** The agent's spec on [Should shellcheck and shfmt gate purba's shell, and at what severity and style?](https://github.com/kalonji-tools/purba/issues/186), as it read on 2026-09-27. It ran each tool on `5bd4a4c`, and names each run that failed.
- **[shell-gate-report](../evidence/a-gate-owns-the-mechanical/shell-gate-report/).** The agent's report on the pull request [chore: gate purba's shell with shellcheck and shfmt](https://github.com/kalonji-tools/purba/pull/197), as it read on 2026-09-27. It runs each gate green and red with the pinned tool.
- **[typos-write-task](../evidence/a-gate-owns-the-mechanical/typos-write-task/).** The agent's task [Let typos write its fix in every file except a generated one](https://github.com/kalonji-tools/purba/issues/251), as it read on 2026-10-03. It names the files that change, and the checks that close it.
- **[typos-binary-spec](../evidence/a-gate-owns-the-mechanical/typos-binary-spec/).** The agent's spec on [The typos hook corrupts a binary file, and the record names no such cost](https://github.com/kalonji-tools/purba/issues/737), as it read on 2026-11-01. It ran the hook on a staged tar, a shell script and a Markdown file, with and without `types = ["text"]`.
- **[typos-toml-defect](../evidence/a-gate-owns-the-mechanical/typos-toml-defect/).** The agent's report of the defect [typos never reads a Cargo.toml or pyproject.toml, and the record says it writes in every file but a generated one](https://github.com/kalonji-tools/purba/issues/738), as it read on 2026-11-01. It plants a misspelling in `Cargo.toml` and in the same bytes under another name.
- **[rust-format-task](../evidence/a-gate-owns-the-mechanical/rust-format-task/).** The agent's task [Let the Rust format hook write its fix](https://github.com/kalonji-tools/purba/issues/252), as it read on 2026-10-03. It names the files that change, and the checks that close it.
