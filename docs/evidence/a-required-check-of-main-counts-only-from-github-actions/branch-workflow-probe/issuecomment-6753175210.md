## Evidence: the environment `sign` refuses a job on a branch and on a pull request

Measured on 2026-11-09, before any spec. The person created the environment `sign`: one deployment branch rule, the branch `main`, `can_admins_bypass` false, and a secret `PROBE_887` that holds no key.

A throwaway branch `probe/887-env-sign` (commit `283c155`, cut from `main` at `26b2f3a`) carried one workflow with two jobs. `in-env` names `environment: sign`. `control` is the same step with no environment. Each step prints its event, its `GITHUB_REF`, and only whether `PROBE_887` is empty. The draft pull request #896 started the `pull_request` run.

```
event          GITHUB_REF                      job       result
push           refs/heads/probe/887-env-sign   in-env    refused, 0 steps ran
push           refs/heads/probe/887-env-sign   control   ran: "PROBE_887 is empty"
pull_request   refs/pull/896/merge             in-env    refused, 0 steps ran
pull_request   refs/pull/896/merge             control   ran: "PROBE_887 is empty"
```

The annotation of each refused job:

```
Branch "probe/887-env-sign" is not allowed to deploy to sign due to environment protection rules.
Branch "refs/pull/896/merge" is not allowed to deploy to sign due to environment protection rules.
```

Runs: [push](https://github.com/kalonji-tools/purba/actions/runs/42711955794) · [pull_request](https://github.com/kalonji-tools/purba/actions/runs/42711981082)

So a workflow on a branch, and a workflow that a pull request runs, gets no secret of `sign`. Each control shows that the event did run a job, so the refusal comes from the environment.

Not measured: that a `workflow_run` job taken from `main` gets the secret. No workflow on `main` names `sign` yet. The first run of the `sign` job after the change merges shows it, before the person moves the pin of `Sign-off`.

The probe left two rejected deployments in the environment `sign`. #896 is closed unmerged and its branch deleted. The person deletes `PROBE_887`.

Assisted-by: Claude:claude-opus-5-5
