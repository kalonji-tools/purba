## Probe results

[The spec](https://github.com/kalonji-tools/purba/issues/949#issuecomment-6836940887) asked for a probe before the first commit. It ran on 2026-11-12 in the public sandbox `snregales-agent/purba-sign-pr-proto`, whose `ci.yml` runs one job `CI` on `pull_request`.

"Old" is `pull_requests[0]` of the run, as `sign.yml:39` reads it on `main`. "New" is the read that the spec plans: `pulls?head=<owner>:<branch>&base=main&state=open`.

| arm | old | new |
|---|---|---|
| A (#1) from `f` into `main`; then B (#2) from `f` into `Y` | B | A |
| C (#3) from `g` into `Y` | C | none |
| C, then its base moved to `main` | C | C |
| a second pull request from `f` into `main` | GitHub refuses it: 422, "A pull request already exists for snregales-agent:f." | |

- **Each run at A's head lists B first.** The run of A and the run of B each list `#2->Y #1->main`. So on `main`, the `sign` job signs B whichever run finishes.
- **A moved base starts no run.** The head of C still has one run. That run's `pull_requests` now names `main` as the base of C, so GitHub reads the list when asked, not when the run starts.

The four arms match the spec. The work goes on to the test, red on `main`.

Assisted-by: Claude:claude-opus-5-5
