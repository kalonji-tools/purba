## Resolved

[`research/project-root.md` at `6b8c57b3`](https://github.com/kalonji-tools/purba/blob/6b8c57b3b241369f28225bbc362a3c29b0ca9695/research/project-root.md), on the branch `research/project-root`. The branch is never merged. The probes are in [`research/project-root/`](https://github.com/kalonji-tools/purba/tree/6b8c57b3b241369f28225bbc362a3c29b0ca9695/research/project-root), one folder for each of 16 tools that ran. cargo-nextest ran inside the cargo probe. Projectile is cited from source only.

Section 2 merges the ways into one list. Section 3 gives each tool's order. Section 4 weighs the hierarchy and the toggle against purba's records, and picks none.

- **When nothing marks the root, a tool takes a folder or refuses.** pytest, Ruff, tox, coverage.py, Vitest and npm take the working folder or a folder near it. Black takes the root of the file system. cargo, Go, git, Jujutsu, pre-commit, Jest and uv's project commands refuse.
- **No command-line tool surveyed has a toggle between a fallback and a refusal.** The one toggle found is in Projectile, an editor package: `projectile-require-project-root` is `t`, `nil` or `prompt`, and the default is `prompt`. Projectile also tries a list of root functions that a user can reorder.
- **A fallback to the working folder moves the id of a test.** With no marker, pytest names one test `a/test_a.py::test_a` from `p`, and `test_a.py::test_a` from `p/a`.
- **A way that reads only the tree keeps one id from any folder.** `go list` prints `example.com/m/a` from `p` and from `p/a`.
- **A shared file with no table for the tool is read in four ways.** Ruff and Black walk on. pytest and tox use it as a fallback. uv refuses. Jest uses its folder.
- **A refusal can name the marker that it found.** Go prints `found .git/config in <dir>/p` and `cd .. && go mod init`.
- **No level of purba's configuration holds the toggle in the case that it is for.** The project's file is absent, the user's and system's files set only a dial that changes no outcome, and no flag selects a test. This line is a judgement.

### Red team

Five probes ran again from the file's own scripts, in a new empty folder. One probe is new.

| claim | probe | result |
|---|---|---|
| with no marker, pytest's id moves with the working folder | pytest 9.2.0, `pytest/run.sh`, section 1 | `a/test_a.py::test_a` from `p`, `test_a.py::test_a` from `p/a`, `p/a/test_a.py::test_a` from a sibling folder |
| uv refuses at a `pyproject.toml` with no `[project]` table | uv 0.13.7, `uv/run.sh`, section 3 | ``error: No `project` table found``, exit 2 |
| uv does not walk on to a `[project]` above that file | new: uv 0.13.7, `o/pyproject.toml` with `[project]`, `o/p/pyproject.toml` with only `[tool.ruff]`, `uv workspace dir` from `o/p/a` | ``error: No `project` table found in: <dir>/o/p/pyproject.toml`` |
| Go's refusal names the `.git` that it found | go 1.26.10, `go/run.sh`, section 2 | `found .git/config in <dir>/p`, `cd .. && go mod init`, exit 1 |
| Jujutsu's hint shows only where the working folder holds `.git` | jj 0.41.0, `jj/run.sh`, section 2 | the hint from `p`; no hint from `p/a` |
| Jest refuses with no `package.json`, even with `--rootDir`, and its documentation says otherwise | jest 30.5.2, `jest/run.sh`, sections 1 and 1b; [`Configuration.md` L1590](https://github.com/jestjs/jest/blob/v30.5.2/docs/Configuration.md?plain=1#L1590) | `Could not find a config file` both times; the documentation says "the `pwd` if no `package.json` is found" |
| Projectile's toggle and its list | [`projectile.el` L406-L416 and L614-L626](https://github.com/bbatsov/projectile/blob/v3.4.0/projectile.el#L406-L416) | `'prompt` is the default; reordering the functions "will alter the project discovery algorithm" |

Not run again: Ruff, mypy, Black, coverage.py, tox, pre-commit, EditorConfig, cargo, git, Vitest and npm. Mercurial, Bazel, Pants and Hatch were not surveyed. No purba wheel was probed, so each line about what purba would do is a judgement.

Assisted-by: Claude:claude-opus-5-5
