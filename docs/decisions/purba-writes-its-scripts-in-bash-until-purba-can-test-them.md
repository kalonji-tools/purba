# purba writes its scripts in bash until purba can test them

## Context and Problem Statement

Every script purba adds needs a language, and a reader needs one place that names it.

Nothing tested purba's shell scripts when purba took this decision.
Every defect in them was found by continuous integration or by a throwaway pull request.
One of them refused the pull request that introduced it.
A language is worth no more here than the runner that can test it.

Two arguments pull toward a typed language, and they select different files.
The calls into GitHub's API sit in the thinnest scripts in the tree.
The scripts holding real branch logic make none of those calls.
Whichever argument is taken, the other set stays in shell.

| calls the scripts made when purba took this decision | n |
|---|---:|
| `git` | 73 |
| `gh` | 19 |
| `jq` | 12 |

In another language each of those git invocations becomes a subprocess call carrying more ceremony than the line it replaces.

## Considered Options

- **Rust, for every script.** A script written in Rust must be compiled before it can gate, so it cannot gate the build that compiles it.
- **Python, now.** It costs a linter and a test runner this project does not use, and it buys nothing shell does not already have.

The trigger for a later change was weighed separately.

- **Once purba is mature.** Nothing decides it, and [Decide the Rust/Python placement rule](https://github.com/kalonji-tools/purba/issues/6) is out of scope for the same reason.

So was the runner.

- **`shellspec`.** `shfmt` strips every nested level from a spec body, because `Describe` and `It` are plain commands to a shell parser.

## Decision Outcome

**Reach:** `scripts/**` `.github/scripts/**` `.github/workflows/*.yml` `/.config/mise.toml` `/.config/tasks.toml` `/.config/gates` `/prek.toml`

**Area:** tooling

**purba writes its scripts in bash.**
Three tools already gate bash, and bash fits the plumbing above.
A change of language is earned by something the new language brings that bash cannot.

**A change to Python is earned when purba runs purba's own test suite.**
One command answers whether purba runs purba's own test suite.
purba runs Python tests and nothing else, so at that point purba can run the scripts' tests.
[bats tests the installed wheel from outside purba](bats-tests-the-installed-wheel-from-outside-purba.md#decision-outcome) keeps the end-to-end test of purba in bats after that point.

**The language the product is written in is not evidence for the language its scripts are written in.**
A script and the product share no reader.
That excludes a pull toward Rust because the product is Rust, and a pull toward Python because the product tests Python.
The trigger above turns on which runner executes a script's tests, so the exclusion leaves it standing.

**`bats` is the runner, and a test of a script ends in `.bats`.**
`bats` survives the formatter, and `shellcheck` reads its test blocks as brace groups.
[A gate owns the mechanical standard](a-gate-owns-the-mechanical.md) puts a writer ahead of a checker, and `shfmt` is a writer.
A `shellspec` file ends in `.sh`, which is the glob every shell task already reads.
The formatter therefore reaches every spec the moment it is written.

**The Python inside `ci.yml` and `daily.yml` is one standing exception.**
A `run:` block asserts the built extension is a real shared object, and no linter reads it.
`ci.yml` holds one, and `daily.yml` holds one for each Python of a job.
A line of `daily.yml` asks each Python for its `sys.base_prefix`.

**A script that needs a Rust library is the other.**
[A script that needs a Rust library is a cargo script](a-script-that-needs-a-rust-library-is-a-cargo-script.md) says what that script is.

**Downside:**

- **Nothing checks this.** An extension shows the language of a script, and no command refuses a script for its language. A reviewer decides whether a `.rs` script needs its library.
- **The trigger cannot be confirmed until purba can meet it.** No reader can test half of this record today.
- **The scripts' test suite is rewritten when the trigger fires.** The tests move with the scripts they cover.
- **Adopting `bats` widens a glob in two files.** A narrowed glob removes a gate and nothing fails.
- **A pull request skips the tests when `.config/gates` on the base branch marks every path the pull request changes `-scripts`.** `.config/mise.lock` locks `bats` and `jq`, so a new version of either starts the tests. A new version of git on the runner can break a script. The next change to a path marked `scripts` finds the break.

## Confirmation

**No command refuses a script for its language.**
A reviewer reads the extension.
The Downside above carries that cost.

`.config/mise.toml` names `bats`.
`mise run test:shell` runs every test under `scripts/test`.
`mise run check` runs that task.
`.github/workflows/ci.yml` runs `mise run test:shell` unless `.config/gates` on the base branch marks every path a pull request changes `-scripts`.
[A path not marked to skip starts the gate](a-path-not-marked-to-skip-starts-the-gate.md) says when a gate skips.
`.github/workflows/sign.yml` waits for `CI`, which requires `Scripts`, so purba does not sign a branch whose test fails.

`shellcheck`, `shfmt` and `editorconfig-checker` gate the shell this record keeps, through `mise run lint`.
The first two read a glob that names `*.sh`, `*.bats` and `*.bash`, so both reach a test file.
`editorconfig-checker` reads every tracked file.

This record refuses `shellspec`, and `.config/mise.toml` does not name it.
