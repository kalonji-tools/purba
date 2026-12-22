## Resolved

The person agreed four answers on 2026-12-20.

1. **The home is a folder on `main`.** Two criteria from the person decided it: "data cannot migrate if we move remote host. and record and findings are disconnected which is already a problem". A folder on `main` moves with git to another host. It sits beside the record that cites it, and one pull request adds both.
2. **The folder is `docs/evidence/<record>/`.** Each record that cites evidence gets one folder, with the name of the record's file. [A record keeps the file name it was born with](https://github.com/kalonji-tools/purba/blob/97002a276215347b1f67b1d19ec37912a8451e33/docs/decisions/a-record-is-rewritten-not-amended.md?plain=1#L59), so the name of the folder holds. A file that two records cite gets a copy in the folder of each record. git stores the same content once.
3. **A copy is byte for byte, and the record's link text names its origin.** The link text names the file, the lines and the commit, for example `[run.py L2054-L2080 at b87d472b](../evidence/<record>/run.py.L2054-L2080)`. The copy holds no header.
4. **The 381 links from records to issue comments are not in this map.** The person asked that they be the follow-up effort after this map.

**What the folder brings with it.** These are not choices. The issues that carry out this decision do them.

- prek excludes `docs/evidence/` from `typos --write-changes`, `trailing-whitespace`, `end-of-file-fixer` and `editorconfig-checker`. Otherwise a hook changes a copy. Today `typos` excludes only `CHANGELOG.md` ([`prek.toml` L96](https://github.com/kalonji-tools/purba/blob/97002a276215347b1f67b1d19ec37912a8451e33/prek.toml#L96)), and the two whitespace hooks exclude nothing ([`prek.toml` L18-L19](https://github.com/kalonji-tools/purba/blob/97002a276215347b1f67b1d19ec37912a8451e33/prek.toml#L18-L19)).
- `lint:links` skips `docs/evidence/`. It reads each tracked file that `.gitattributes` does not mark as generated ([`check-links.sh` L29-L31](https://github.com/kalonji-tools/purba/blob/97002a276215347b1f67b1d19ec37912a8451e33/scripts/check-links.sh#L29-L31)). An old copy can hold a link to a deleted branch.
- A record decides the folder. That record is the folder's register and names its reader, because "A location does not open without a reader and a register" ([L94](https://github.com/kalonji-tools/purba/blob/97002a276215347b1f67b1d19ec37912a8451e33/docs/decisions/a-register-belongs-to-one-location.md?plain=1#L94)).
- A copy that a later change removes stays in every full clone.

**Facts.** The probe ran on `origin/main` at `97002a27`. Its commands are below.

- Records cite 99 files at commits that only side branches hold. They come from 48 records and 76 commits. [What do purba's prototype and research branches hold, and what cites each one?](https://github.com/kalonji-tools/purba/issues/1648#issuecomment-7893439133) counts 77 commits with its own matcher, which also reads commit links.
- 14 of the 99 files are cited by 2 to 5 records.
- The 99 files hold 2.79 MB as whole files. 10 of them are above 64 KB: 5 are `run.py`, and 5 are `research/*.md`. The home keeps an excerpt of each of those, not the whole file.
- Without the `run.py` and `research/*.md` files, 69 files hold 0.7 MB. `main` holds 4.4 MB, and `docs/decisions/` holds 1.2 MB.
- 381 links in 95 records point to an issue comment.

**Considered and not taken.**

- An issue comment, where 381 links from records already point. Not taken: a comment does not move with git to another host, and it sits apart from the record.
- A copy inside the record, in a `<details>` block. Not taken: it breaks [An artifact holds the minimum that conveys its point](https://github.com/kalonji-tools/purba/blob/97002a276215347b1f67b1d19ec37912a8451e33/docs/decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md?plain=1#L33), and the records grow from 1.2 MB to about 1.9 MB.
- A second repository, archived. Not taken: it sits outside the review of purba, and apart from the record.
- A folder for each record inside `docs/decisions/`. Not taken: 48 folders mix with 168 records, and `list:records` lists the entries of `docs/decisions/` ([`list-records.sh` L103](https://github.com/kalonji-tools/purba/blob/97002a276215347b1f67b1d19ec37912a8451e33/scripts/list-records.sh#L103)). What it does with a folder was not probed.
- A folder for each branch. Not taken: a deleted branch names it, and it sits apart from the record.
- A header in each copy. Not taken: the copy is then not byte for byte, and a JSON file takes no comment.
- A `SOURCES` file in each folder. Not taken: it adds 48 files that must agree with the records.
- The 381 links to issue comments in this map. Not taken: the Destination covers the evidence on a branch.
- A tag, a commit on no ref, a gist, a release asset, an attachment, the wiki, Git LFS and Software Heritage. Not taken: the person rejected a tag before this map. Nothing promises that a commit on no ref stays. A user owns a gist. Software Heritage keeps only what one of its visits saw. [Where can a file that purba cites as evidence live so that it outlives the branch that made it, and what does each place keep?](https://github.com/kalonji-tools/purba/issues/1649#issuecomment-7893356865) found that the other four do not fit.

**Two questions this answer makes sharp.**

- [How does the evidence that records cite move to `docs/evidence/<record>/`, and when is each of the 186 side branches deleted?](https://github.com/kalonji-tools/purba/issues/1654)
- [What rule replaces "a throwaway branch, never merged", where is it written, and when is a new branch deleted?](https://github.com/kalonji-tools/purba/issues/1655)

<details><summary>The probe</summary>

```bash
git fetch --prune origin && git rev-parse origin/main    # 97002a276215347b1f67b1d19ec37912a8451e33
# each record link that pins a SHA
git grep -o -I -E 'https://github\.com/kalonji-tools/purba/(blob|tree)/[0-9a-f]{7,40}/[^)#?> `]*' origin/main -- 'docs/decisions/*.md'
# keep a pair when main does not hold the commit and a side branch does
git merge-base --is-ancestor <sha> origin/main
git for-each-ref --contains <sha> refs/remotes/origin
# the size of each pair: a file, or the sum of a folder
git cat-file -s <sha>:<path>
git ls-tree -r -l <sha>:<path>
# the sizes of main and of the records
git ls-tree -r -l origin/main
git ls-tree -r -l origin/main docs/decisions
# links from records to an issue comment
git grep -o -I -E 'https://github\.com/kalonji-tools/purba/issues/[0-9]+#issuecomment-[0-9]+' origin/main -- 'docs/decisions/*.md'
```

</details>

Assisted-by: Claude:claude-opus-5-5
