## Implemented

Five commits, and every gate was run **green and red with the pinned tool**, not with a copy of it.

| # | commit | |
|---|---|---|
| 1 | `a824347` | the 288-line machine patch, 32 bracket rewrites read, one reverted |
| 2 | `cd9b6a9` | `.editorconfig` and the reformat, 6 of 10 files |
| 3 | `0217a2e` | 42 wraps, 6 exclusions |
| 4 | `4f45d6d` | `.shellcheckrc`, 10 suppressions, 3 hooks, 3 roster entries, `mise.lock` |
| 5 | `45a79ab` | the record rewritten |

`mise run preflight` exits 0. `prek run --all-files` passes all 18 hooks.

### ⚠️ What the plan did not predict

**The wrap method introduced four corrupted strings, and the collapse proof could not see them.** Collapsing a backslash-newline reverses the corruption *textually* while leaving it in the runtime value, so it reported equality. A comment-aware single-quote sweep is what found them:

| corrupted | had it shipped |
|---|---|
| 4 × `refuse '…'` in `check-records.sh` | a literal `\` and newline in every record refusal |
| `required=$'…'` | the section list corrupted — the record checker's own data |
| ⚠️ **`sign-branch.sh`'s `--exec`** | **a newline in the command git refuses one in**, directly under a comment saying so. This is the command a person runs to sign a branch |

Fixed by converting four strings to double quotes, proven byte-identical, and by hoisting two commands into variables so an exclusion could reach the long line.

**Six exclusions, not three.** Each is a language limit rather than a style lapse: `$'…'` and `'…'` keep the backslash (three lines), a TOML inline table admits no newline, git refuses a newline in an `--exec`, and one Markdown link holds a **100-character URL** at ten columns of indent.

⚠️ **One is wider than its line, and the mechanism forced it.** Inside a YAML block scalar there is no line-scoped exclusion: an indented directive is *posted as part of the comment the workflow writes*, and one at the first column ends the block. So `records.yml`'s single step is excluded whole, and the record's downside now says so.

**`sign.yml`'s `--exec` did not need an exclusion after all** — a folded `>-` scalar joins to a byte-identical single line with no newline. That was your suggestion, and it removed a 115-line step-scoped exclusion. The security property was re-measured before adopting it: the outer shell expands neither the single-quoted form nor `"$ACCEPT_EXEC"`, so `$TRAILER` still reaches the replay as data.

### ⚠️ Three things that only appear when the gate runs as a hook

| | |
|---|---|
| `SC1091` | a hook passes one file at a time, so the `# shellcheck source=` directives need `-x`. A whole-tree run never showed it |
| the binary is `ec` | the roster name is `editorconfig-checker`; the package ships the short name |
| ⚠️ `SC1123` | **shellcheck refuses a directive in front of an `elif`**, and mine broke the parse. It moved onto the whole `if`. A comment line beginning `# shellcheck` is also read as a directive, so the prose had to be reworded |

### Also different from the plan

- **`switch_case_indent = true`** was added: shfmt's default puts a case arm at the same column as `case`, which hides the block.
- **The *"Never widen this list"* comment needed no rewrite.** It governs the pattern list, which the formatter never touched — the spec and plan both claimed otherwise.
- **The pinned tools are not the versions measured with:** `shfmt` 3.14.1 against 3.13.1, `ec` 3.11.3 against 3.6.1. Both agree — identical formatting, same directives honoured.
- **`mise run records` still refuses three records** — `a-commit-outlives-its-review`, `purba-parses-python-with-ruff` and `the-crate-carries-an-rlib`. Pre-existing, byte-identical to `main`'s output, and [#89](https://github.com/kalonji-tools/purba/issues/89)'s.

### The controls that matter

| control | result |
|---|---|
| every `shellcheck` suppression stripped | **14** findings return |
| stripped, and `.shellcheckrc` removed too | **2** — so `enable=all` accounts for twelve |
| every `editorconfig-checker` exclusion stripped | **6** refusals, one per excluded line |
| a style demanding tabs | **72** refusals — the style file is read |
| the record checker's output, before and after | **byte-identical** |

Assisted-by: Claude:claude-opus-5
