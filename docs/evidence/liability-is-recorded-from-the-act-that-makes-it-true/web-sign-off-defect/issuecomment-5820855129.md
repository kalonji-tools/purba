## The web sign-off exception is measured, and the scope grows by one

[#176](https://github.com/kalonji-tools/purba/pull/176) took both controls under one reading of the setting, eight minutes
apart. The full readings are on that pull request.

| | reading 1 | reading 2 |
|---|---|---|
| taken | `2026-09-24T19:13:25Z` | `2026-09-24T19:21:12Z` |
| `web_commit_signoff_required` | `true` | `true` |
| commit | `9b7be75` | `a8e6183` |
| made by | the web editor | the Update with merge commit button |
| committer | `GitHub` | `GitHub` |
| signature | verified, `valid` | verified, `valid` |
| `Signed-off-by:` | **present** | **absent** |

So the record's exception is true and stated too wide. The phrase *a commit made
in its web interface* sweeps in a commit the setting does not reach. The three
sentences after it are untouched by this.

This replaces the `[B]` inference that stood on `a8c9dec` alone, and the state of
the setting is now read rather than assumed.

A third reading was taken alongside. `Origin` runs again on the push the button
makes, in run `36047500662`, and it names `a8e6183`. That had been asserted here
and never measured.

## The dropdown holds a second option

The Update branch control is a dropdown. Its default writes a merge commit. Its
other entry, **Update with rebase**, rebases the branch and force pushes it, so
it writes no merge commit at all.

A contributor who picks it meets no refusal. That is the first branch of this
issue's `Done when`, and no file here names it.

So this issue now also names that option in `CONTRIBUTING.md`. It is not named
before it is measured: a rebase rewrites every commit it replays, and a branch
that lost its trailers would be refused by `Origin`, which would make a
recommendation into a trap.

[#180](https://github.com/kalonji-tools/purba/pull/180) is the instrument. It measures what the rebase does to a
`Signed-off-by:` trailer, to the committer field and to the signature.

Assisted-by: Claude:claude-opus-5
