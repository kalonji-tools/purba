## What happens

`lint:links` checks each web link in a file that a branch changes, on the network. When the site of such a link does not answer in time, or answers 503, the lint refuses the branch. `Quality` then fails, `CI` fails with it, and `Sign-off` waits until somebody reruns the job. On #933, the rerun passed both times. No fault of the change caused any of these:

| where | link | answer |
| --- | --- | --- |
| [the control arm](https://github.com/kalonji-tools/purba/issues/926#issuecomment-6779485337), pushes 3 and 4 | a `github.com` link in `.config/tasks.toml` | 503, on Linux and on macOS |
| [#933](https://github.com/kalonji-tools/purba/pull/933) at `88210fd`, [run 43061327780](https://github.com/kalonji-tools/purba/actions/runs/43061327780) | `https://pyo3.rs/v0.29.2/building-and-distribution…` in `.config/mise.toml:116` and `.config/tasks.toml:173` | timed out |
| #933 at `3c88779`, [run 43074911472](https://github.com/kalonji-tools/purba/actions/runs/43074911472) | the same two links | timed out |

## Why it matters now

[One workflow runs every gate of a pull request](https://github.com/kalonji-tools/purba/blob/7bb2b99/docs/decisions/one-workflow-runs-every-gate-of-a-pull-request.md): `Sign-off` waits for `CI` alone, and `CI` requires `Quality` and `Quality-macOS` to succeed. So a site that is slow for a minute holds back the merge of every branch that touches a file with a link to it. `.config/mise.toml` and `.config/tasks.toml` change often, and each holds links to outside sites.

## Facts

- [`scripts/check-links.sh:85-86`](https://github.com/kalonji-tools/purba/blob/7bb2b99/scripts/check-links.sh#L85-L86) runs lychee over the changed files with `--scheme https --scheme http`.
- `[tool.lychee]` in `pyproject.toml` sets no timeout and no count of retries, so lychee runs with its own defaults.
- [The link gate refuses a link that answers 503, and says that it did not answer](https://github.com/kalonji-tools/purba/issues/523) decided that a 503 refuses the branch, and that the refusal says the site did not answer.

## Question

How does `lint:links` tell a dead link from a site that did not answer in time, so that a slow site outside purba does not hold back `Sign-off`?

Assisted-by: Claude:claude-opus-5-5
