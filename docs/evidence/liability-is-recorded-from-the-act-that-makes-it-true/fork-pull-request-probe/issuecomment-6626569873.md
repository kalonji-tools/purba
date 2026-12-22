## Measured: a pull request from a fork, after #764

[#771](https://github.com/kalonji-tools/purba/pull/771) came from `snregales-agent/purba`, on `main` at `2159262`. It closes unmerged.

| event | run | conclusion | check run lands on |
|---|---|---|---|
| `pull_request`: Quality, Build, Scripts | [41801506531](https://github.com/kalonji-tools/purba/actions/runs/41801506531), [41801506518](https://github.com/kalonji-tools/purba/actions/runs/41801506518), [41801506482](https://github.com/kalonji-tools/purba/actions/runs/41801506482) | success | the pull request's head `8d2c65a` |
| `pull_request`: Sign-off | [41801506477](https://github.com/kalonji-tools/purba/actions/runs/41801506477) | failure, at the step "Refuse a pull request from a fork" | the pull request's head `8d2c65a` |
| `workflow_run`: Sign-off, one for each gate | [41801529428](https://github.com/kalonji-tools/purba/actions/runs/41801529428), [41801534790](https://github.com/kalonji-tools/purba/actions/runs/41801534790), [41801643036](https://github.com/kalonji-tools/purba/actions/runs/41801643036) | skipped | the head of `main`, `2159262` |

After the three runs, the head of `main` carried six check runs: three `Analyze` runs with `success`, and three `sign` runs with `skipped`. None failed, and none was cancelled. No other run started in that window.

Assisted-by: Claude:claude-opus-5-5
