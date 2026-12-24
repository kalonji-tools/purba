## Resolution

Done on 2026-12-21, as [the spec](https://github.com/kalonji-tools/purba/issues/1658#issuecomment-7918952350) says. The person agreed it.

**What happened.**

- The probe ran again on `main` at `de3e48e6`. It found the same 93 branches at the same tips as the table in the spec.
- The undo works on a commit that a branch held a few seconds before. One push deleted `proto/1016-no-literal`. Then `POST /repos/kalonji-tools/purba/git/refs` made the branch again at `3087cb08`, and `git ls-remote` read that tip back.
- One `git push --atomic`, with a lease on each tip, deleted the 93 branches. Git printed 93 `[deleted]` lines, and the push exited 0.
- `git ls-remote --heads origin` now lists 96 branches. None of them is one of the 93. They are the 93 branches of the second wave, `main`, `bump/rust-nightly` and `refactor/1675-one-fork-module`.

**The undo.** The table in the spec holds the name and the tip of each deleted branch. `gh api -X POST repos/kalonji-tools/purba/git/refs -f ref=refs/heads/<name> -f sha=<tip>` makes a branch again while GitHub keeps the commit.

**Facts that the second wave needs.**

- The 93 branches of [the second wave](https://github.com/kalonji-tools/purba/issues/1659) are still on `origin`, and the issue that blocked it is closed.
- The undo works seconds after a delete. Nobody knows how long GitHub keeps a commit that no branch holds.
- [A prototype's branch goes when its map closes](https://github.com/kalonji-tools/purba/blob/de3e48e6766ee2e54607dcb163bac341b0036112/docs/decisions/a-prototypes-branch-goes-when-its-map-closes.md?plain=1#L34) says "No probe tried that undo". This try is the first.

<details><summary>The commands</summary>

```bash
# step 1: the probe of the spec, then compare its table with the posted one
diff table-spec.tsv table.tsv    # no difference
# step 2: the undo
git push origin --force-with-lease=refs/heads/proto/1016-no-literal:3087cb0807e7ca2fbf215b08de2d8daafa3c2c97 :refs/heads/proto/1016-no-literal
git ls-remote origin refs/heads/proto/1016-no-literal    # nothing
gh api -X POST repos/kalonji-tools/purba/git/refs -f ref=refs/heads/proto/1016-no-literal -f sha=3087cb0807e7ca2fbf215b08de2d8daafa3c2c97
git ls-remote origin refs/heads/proto/1016-no-literal    # 3087cb0807e7ca2fbf215b08de2d8daafa3c2c97
# step 3: one lease and one delete for each row of the table
git push --atomic origin --force-with-lease=refs/heads/<name>:<tip> … :refs/heads/<name> …
# step 4
git ls-remote --heads origin
```

</details>

Assisted-by: Claude:claude-opus-5-5
