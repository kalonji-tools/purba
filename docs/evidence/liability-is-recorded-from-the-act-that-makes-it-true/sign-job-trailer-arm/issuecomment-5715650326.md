## Arm L: the trailer on every commit is positive, and it costs one click

The head-only design was refused, so the job replays the branch instead of amending its head. This was measured because it is behaviour that nobody had run.

```
git rebase "$base" --exec \
  'git log -1 --format="%(trailers:key=Accepted-by)" | grep -q . ||
     git commit --amend --no-edit --trailer "$TRAILER"'
```

A three-commit pull request was approved **once**. All three commits took the trailer. **The approval survived a rewrite of every SHA on the branch** and re-pointed at the new head. `Sign-off` was posted, and `gh pr merge --rebase` returned 0 without `--admin`.

| commit on `main` | carries `Accepted-by:` |
|---|---|
| `eb86e54` arm L commit 1 of 3 | **yes** |
| `2590c66` arm L commit 2 of 3 | **yes** |
| `9fe9b65` arm L commit 3 of 3 | **yes** |

The `grep -q .` guard is what makes a re-run on `synchronize` idempotent. A commit that already carries the trailer is replayed and not amended, so the SHAs settle and the push stops. Without it the job rewrites the branch on each run and never reaches a fixed point.

Artifacts are on `proto/103-check-run`. `06-sign-l.yml` is the closest of them to what purba should ship. It still does not refuse a pull request from a fork, which #102 owns.
