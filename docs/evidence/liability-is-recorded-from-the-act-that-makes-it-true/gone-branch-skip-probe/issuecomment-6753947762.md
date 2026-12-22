## The skip, measured on `main` after the merge

[The pull request that answers this issue](https://github.com/kalonji-tools/purba/pull/895) merged as `681e902`. A finished gate reads `sign.yml` from `main`, so the new `if:` could run only after that.

A probe opened [a draft pull request](https://github.com/kalonji-tools/purba/pull/897) from `681e902`, closed it 20 seconds later, and deleted its branch. Its three gates then finished, and each one started a `sign` run on the gate-completed event:

| gate | finished | `sign` run | conclusion on `681e902` |
|---|---|---|---|
| Quality | 22:58:42Z | [42716585428](https://github.com/kalonji-tools/purba/actions/runs/42716585428) | skipped |
| Build | 23:02:20Z | [42717098749](https://github.com/kalonji-tools/purba/actions/runs/42717098749) | skipped |
| Scripts | 23:08:01Z | [42717919333](https://github.com/kalonji-tools/purba/actions/runs/42717919333) | skipped |

The head of `main` holds no failed `sign` check run.
The one other `sign` run on it in that window, [42717207659](https://github.com/kalonji-tools/purba/actions/runs/42717207659), belongs to #898 and succeeded.

The refusal half was proven before the merge by `scripts/test/write-acceptance-trailer.bats`.

Assisted-by: Claude:claude-opus-5-5
