## Resolved

[The findings](https://github.com/kalonji-tools/purba/issues/1649#issuecomment-7893346953) are posted to this issue. No branch, tag, gist or attachment was made.

- **A commit that no ref holds still opens today, but nothing promises it will.** GitHub's blog says "Normally, we don’t remove any unreachable data". No page says for how long.
- **`refs/pull/<n>/head` holds the last head of each of the 640 pull requests.** A head that a force push replaced is on no ref.
- **Four places keep a file apart from its branch and give a link to one line:** a tag, a folder on `main`, a second repository, and Software Heritage. Each has a cost. A clone downloads every tag. A folder on `main` goes through review and stays in every full clone. A second repository is outside purba's review. Software Heritage keeps only what a visit saw.
- **A gist and git notes give line links, with limits.** A user owns a gist, not the organization. GitHub stopped showing notes in 2014.
- **Release assets, attachments, the wiki and Git LFS do not fit.** purba has no release and no wiki. An attachment takes no `.rs` or `.toml` file.
- **The docs do not say whether a link that names a deleted branch opens a tag of the same name.** No probe created a ref.

[What must the home of a branch's evidence guarantee, and which branches does it cover?](https://github.com/kalonji-tools/purba/issues/1647) weighs these places.

The session that filed this issue checked 5 claims again on 2026-12-20:
`git ls-remote origin 'refs/pull/*/head'` gives 640 · the repository answers `has_wiki=false` · 0 releases · 0 tags · the quote matches the fetched blog text.

Assisted-by: Claude:claude-opus-5-5
