# A link whose server does not answer passes the link gate with a warning

## Context and Problem Statement

The online leg of `mise run lint:links` reads each web link in a file that a branch changes.
lychee prints a tag before each link it cannot reach.

| tag | what happened |
|---|---|
| `[404]` | the page is gone |
| `[TIMEOUT]` | the server did not answer in time |
| `[503]` | the server is unavailable |
| `[429]` | the server limits how often the checker asks |

The gate refused each tagged link.
So a server outside purba turned `CI` red.
`Sign-off` then waited for a rerun.

| where | server | what lychee printed | rerun |
|---|---|---|---|
| [issuecomment-6779485337.md L56-L57, L61](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/prototype-control-arm/issuecomment-6779485337.md), pushes 3 and 4 | `github.com` | `[503]` | none |
| [13_Quality.txt L325 in run 43061327780, job 130664524063](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/pyo3-timeout-in-ci/13_Quality.txt#L325), [13_Quality.txt L1212 in run 43061327780, job 130664524063](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/pyo3-timeout-in-ci/13_Quality.txt#L1212) | `pyo3.rs` | `[TIMEOUT]`, after 88 s of retries | [passed](https://github.com/kalonji-tools/purba/actions/runs/43061327780) |
| [1_Quality.txt L1043 in run 43074911472, job 130712090923](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/pyo3-timeout-in-quality/1_Quality.txt#L1043) | `pyo3.rs` | `[TIMEOUT]` | [passed](https://github.com/kalonji-tools/purba/actions/runs/43074911472) |
| [9_Quality.txt L506 in run 50033805608, job 154238454998](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/bats-docs-429-on-a-pull-request/9_Quality.txt#L506) | `bats-core.readthedocs.io` | `[429]` | [cancelled](https://github.com/kalonji-tools/purba/actions/runs/50033805608) |
| [10_Quality.txt L1081 in run 50180924810, job 154753342859](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/bats-docs-429-on-main/10_Quality.txt#L1081), on `main` | `bats-core.readthedocs.io` | `[429]` | [none](https://github.com/kalonji-tools/purba/actions/runs/50180924810) |
| [12_Quality.txt L1232 in run 50340539688, job 155291788539](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/bats-and-pytest-docs-429/12_Quality.txt#L1232) | `bats-core.readthedocs.io`, `docs.pytest.org` | `[429]` | [none](https://github.com/kalonji-tools/purba/actions/runs/50340539688) |

| fact | source |
|---|---|
| a 429 says that the server limits how often the checker asks | [RFC 6585, section 4](https://www.rfc-editor.org/rfc/rfc6585.html#section-4) |
| in each run of a `[429]` above, only `Quality` and `CI` failed, and the link gate refused only the `[429]` lines | [issuecomment-7894108050.md L47](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/rate-limit-probes/issuecomment-7894108050.md) |

## Considered Options

- **Refuse a link whose server does not answer, as a dead link.** A slow server then holds back the merge of each branch that touches a file with a link to it.
- **Refuse a link whose server answers 429, as a dead link.** A server that limits how often the checker asks then holds back the merge in the same way, though the page is there.

## Decision Outcome

**Reach:** `scripts/check-links.sh` `scripts/report.sh` `scripts/test/check-links.bats` `scripts/test/report.bats` `/pyproject.toml` `/CONTRIBUTING.md`

**Area:** writing

**A link whose server does not answer in time, or answers 503 or 429, passes the online leg of the link gate with a warning.**
A 429 says that the checker asked too often ([RFC 6585, section 4](https://www.rfc-editor.org/rfc/rfc6585.html#section-4)).
It says nothing of the page, as a 503 says nothing of it.
`check-links.sh` sends each `[TIMEOUT]`, `[503]` and `[429]` line to the warning, and every other line that lychee starts with `[` to the refusal.
The warning names each link under the file that holds it, as a refusal does.
[An unpublished comment carries what no other location carries](an-unpublished-comment-carries-what-no-other-location-carries.md) holds the rest of the link gate.

**Downside:**

- **A link to a server that never answers passes on every push.** Only the warning names it.
- **A page that always answers 503 or 429 passes too.**
- **A warning stops no job.** Nobody has to read it.

## Confirmation

`scripts/test/check-links.bats` gives the script fakes of lychee that print `[TIMEOUT]`, `[503]`, `[429]` and `[404]` lines.
It expects a warning for `[TIMEOUT]`, `[503]` and `[429]`, and a refusal for `[404]`.
It expects each link under the file that holds it.
`scripts/test/report.bats` expects a warning to write `::warning::` on a runner, and to leave the exit code at 0.
`mise run test:shell` runs both.
`Scripts` runs that task on a pull request that changes a path that starts the script tests.

[How does `lint:links` tell a dead link from a site that did not answer in time, so that a slow site outside purba does not hold back `Sign-off`?](https://github.com/kalonji-tools/purba/issues/938) holds the runs of `[TIMEOUT]` and `[503]` above, in [issue-938.md L3-L9](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/timeout-defect/issue-938.md).
[Does a link whose server answers 429 pass the online leg of the link gate with a warning, as a 503 does?](https://github.com/kalonji-tools/purba/issues/1615) holds the runs of `[429]`, in [issuecomment-7893623588.md L83-L108](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/rate-limit-probes/issuecomment-7893623588.md).

## Evidence

- **[pyo3-timeout-in-ci](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/pyo3-timeout-in-ci/).** The log of the `Quality` job in the first attempt of `CI` run 43061327780, on a pull request. The link gate printed `[TIMEOUT]` for two links to `pyo3.rs`, and the job failed.
- **[pyo3-timeout-in-quality](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/pyo3-timeout-in-quality/).** The log of the `Quality` job in the first attempt of `Quality` run 43074911472, on the same pull request. The link gate printed `[TIMEOUT]` for the same two links, and the job failed.
- **[bats-docs-429-on-a-pull-request](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/bats-docs-429-on-a-pull-request/).** The log of the `Quality` job in the first attempt of `CI` run 50033805608, on a pull request. The link gate printed `[429]` for a link to `bats-core.readthedocs.io`, and the job failed.
- **[bats-docs-429-on-main](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/bats-docs-429-on-main/).** The log of the `Quality` job of `CI` run 50180924810, on a push to `main`. The link gate printed `[429]` for a link to `bats-core.readthedocs.io`, and the job failed.
- **[bats-and-pytest-docs-429](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/bats-and-pytest-docs-429/).** The log of the `Quality` job of `CI` run 50340539688, on a pull request. The link gate printed `[429]` for a link to `docs.pytest.org` and three links to `bats-core.readthedocs.io`, and the job failed.
- **[prototype-control-arm](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/prototype-control-arm/).** The agent's resolution of [Set up the repository of the prototype, and run today's CI there as the control arm](https://github.com/kalonji-tools/purba/issues/926), as it read on 2026-11-10. It runs purba's CI in a repository of the agent's account, where `lint:links` got a 503 from `github.com` on two pushes.
- **[rate-limit-probes](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/rate-limit-probes/).** The agent's two probes on [lint:links refuses a branch when an outside site answers 429, so CI goes red on no fault of the change](https://github.com/kalonji-tools/purba/issues/1615), as they read on 2026-12-20. They list four runs of `CI` that met a 429, and the jobs that failed in each.
- **[timeout-defect](../evidence/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning/timeout-defect/).** The agent's report of the defect [lint:links refuses a branch when an outside site does not answer in time, so CI goes red on no fault of the change](https://github.com/kalonji-tools/purba/issues/938), as it read on 2026-11-11. It lists the runs where a 503 or a timeout from an outside site refused a branch.
