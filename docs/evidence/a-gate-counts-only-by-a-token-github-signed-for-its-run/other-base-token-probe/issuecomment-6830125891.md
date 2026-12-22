## Probe, step 1 of the check of the spec

Run on 2026-11-12 in [`snregales-agent/purba-gate-token-proto`](https://github.com/snregales-agent/purba-gate-token-proto), as [the probe plan](https://github.com/kalonji-tools/purba/issues/899#issuecomment-6828540141) says. The sandbox is public: while it was private, GitHub made no run of `pull_request`.

The way holds, and the prototype refuses it.

### The arms

`verdicts <head> CI` read each arm through `check-run.sh` of `main` at `df614c8`, and through the prototype.

| arm | runs | `main`'s `check-run.sh` | the prototype |
|---|---|---|---|
| 1, 2: A into `main`, then B from the same branch into `evil` | [A](https://github.com/snregales-agent/purba-gate-token-proto/actions/runs/43260090088) `failure`; [B](https://github.com/snregales-agent/purba-gate-token-proto/actions/runs/43260202015) `success`, last | `CI success` | `CI failure` |
| 3: C into `evil`, then its base moved to `main` | [C](https://github.com/snregales-agent/purba-gate-token-proto/actions/runs/43260232835) `success` at 16:34:55; base moved at 16:35:23; no run after it | `CI success` | `CI none` |
| 4: a rerun of A | A, attempt 2, `failure`, last | `CI failure` | `CI failure`, by the token of attempt 2 |
| 5: Dependabot | none: from 16:38 to 16:55, after a change of its config, Dependabot opened no pull request and made no run; the person said "give up on dependabot" | | |

The prototype said why it refused each run:

| run | `ref` | `base_ref` |
|---|---|---|
| B | `refs/pull/2/merge` | `evil` |
| C | `refs/pull/3/merge` | `evil` |

### One real token

The token of A, attempt 1:

| claim | value |
|---|---|
| `iss` | `https://token.actions.githubusercontent.com` |
| `aud` | `purba-gate` |
| `event_name` | `pull_request` |
| `ref` | `refs/pull/1/merge` |
| `base_ref` | `main` |
| `run_id`, `run_attempt` | `43260090088`, `1` |
| `check_run_id` | `131328710920`, the id of the job |
| `exp` less `iat` | 300 s |
| header | `RS256`, with a `kid` of GitHub's key set |

The claims are strings, `run_id` among them.

### Other facts

- After the rerun, the run lists one artifact, `gate-token-2`.
- The runs of A and B each list the pull requests `2` into `evil` and `1` into `main`, in that order. So the first entry of A's run is B. [A Sign-off that the sign job writes for one pull request stands on each pull request at the same head](https://github.com/kalonji-tools/purba/issues/949) reads that list.

### Not measured

- A fork at the same head.
- A key that GitHub takes out of its set.
- Whether a run on a pull request from Dependabot can ask for a token. Step 4 of the check measures it after the merge, on a pull request of Dependabot that `@dependabot rebase` runs again. If it cannot, the issue reopens with that result.

Assisted-by: Claude:claude-opus-5-5

