## Task

**Make the failure report of `bump.yml`, `release.yml` and `publish.yml` go only to an issue that the workflow opened.**
File: `.github/scripts/report-run-failure.sh`

**Done when** `report-run-failure.sh` finds an open issue whose title matches and whose author is not `app/github-actions`, opens an issue of its own, and does not comment on the other one. A case in `scripts/test/report-run-failure.bats` checks it.

## The claim that is false

`.github/scripts/report-run-failure.sh:2` says:

> Say that a run broke, where somebody reads it.

`docs/decisions/a-workflow-is-granted-an-identity-not-a-power.md:54` and `:56` say the script "opens or comments on an issue" and is "the only thing that reports a failed run of its workflow".

## What it actually does

Against `main` at `78232b7`.

The script lists the open issues and takes the first whose title is `The nightly bump failed`, `The release run failed` or `The publish run failed` (`.github/scripts/report-run-failure.sh:130-132`).
It reads no author, so any account that can open an issue can open one with that title. The repository is public.

A `gh` on `PATH` that answers `issue list` with one open issue, `#901 The publish run failed`, which a stranger opened:

```
$ GH_REPO=kalonji-tools/purba report-run-failure.sh publish https://example.invalid/run/1 48
https://example.invalid/issues/901#c
commented on #901 rather than opening a second issue
exit 0
```

It ran `gh issue comment 901 … --body It failed again: https://example.invalid/run/1`.
The stranger's issue then holds the report. It carries no `bug` label unless its author set one, and its author can close it.
The genuine reports were opened by `app/github-actions` (#199, #297).

## Where it came from

The `/improve` of 2026-11-06 found it, and reproduced it on `78232b7` with that `gh`.

Assisted-by: Claude:claude-opus-5-5
