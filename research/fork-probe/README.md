# Fork probe

The probe behind [Can a recorded session be cut at a person's message and resumed as a trial?](https://github.com/kalonji-tools/purba/issues/1377).
The answer and the token counts are in that issue.

## The cut

Session `e6d338a8`, the build of #1346, recorded on 2026-11-30.
Line 1082 is the typed "agree".
The cut copy keeps lines 1 to 1081.
At that message the build stood on `main` at `5b865184`, with one uncommitted Edit to `tests/kinds.bats`.

## Run

The paths in the scripts are those of the machine that ran them.

1. `01_find_agree.sh` lists the typed "agree" prompts, and `02_size_agree.sh` sizes the reply to each.
2. `03_setup.sh` builds a scratch `HOME` with a copy of `~/.claude`, the cut copy, and a clone at the recorded worktree path. The clone holds the base commit plus the replayed Edit.
3. The person runs `04_creds.sh`, because it copies the login.
4. `05_trial.sh` runs two forks back to back. `halt_hook.sh`, loaded through `guard.json`, denies the first tool call of each fork and stops it.
5. `06_cleanup.sh` deletes the scratch `HOME`, the login copy and the clone.

## Not kept

The trial outputs hold the text of a recorded session, so they stay off this branch.
