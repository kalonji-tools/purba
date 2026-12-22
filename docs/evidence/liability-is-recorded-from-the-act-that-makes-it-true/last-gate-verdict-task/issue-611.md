## Question

**The sign job reads the last gate as having no verdict, and nothing starts it again.**

[Liability is recorded from the act that makes it true](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/liability-is-recorded-from-the-act-that-makes-it-true.md) says that the job "now waits for every required context it does not post itself before it rewrites anything, so the third case cannot arise", and that "a gate concluding is one of the events that starts this job". On [pull request 610](https://github.com/kalonji-tools/purba/pull/610), at head `04058df`, the gate that concluded last started the job, and the job read that gate as having no verdict. No later event started it, so `Sign-off` was never written, and the pull request stayed blocked with every check green.

| time (UTC) | what | evidence |
|---|---|---|
| 15:43:12 | the approval starts `sign`. `Build` is still running, so the job writes nothing | run 39628231157: "a gate is not green on this head, so there is nothing to accept yet" |
| 15:43:44 | the check run `Build` completes | `completed_at` of `Build` on `04058df` |
| 15:43:47 | the workflow `Build` completes | the run's `updated_at` |
| 15:43:50 | `Build` completing starts `sign` through `workflow_run` | run 39628327013, attempt 1 |
| 15:43:57 | the job reads "Build has no verdict on 04058df… yet", and writes nothing | the log of that attempt |
| 16:18 | a manual re-run of 39628327013 reads `Build` green, rewrites the branch, and posts `Sign-off` | attempt 2. The head became `24f37f6` |

`Scripts` and `Quality` had concluded before `Build`, so `Build` was the last event that could start the job. Thirteen seconds after the check run completed, `check-runs` on the head still gave it no verdict.

The only recovery was a re-run by hand. The record names none for this case.

Assisted-by: Claude:claude-opus-5-5
