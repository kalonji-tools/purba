# A record keeps a copy of the evidence it cites

## Context and Problem Statement

A prototype or a research left its results on a branch that never merged.
A record cited a result by a link to a commit on that branch.
So no branch could go, and the branches grew in number.

A record also cited comments, issue bodies and the logs of CI runs on GitHub.
None of them moves with git to another host, and GitHub deletes the log of a CI run.
Some lines of records took a fact from a [post pass](../../CONTEXT.md#post-pass).
A post pass helps only the review of its pull request.

| fact | source |
|---|---|
| `origin` held 186 branches beside `main`, and 48 records cited 77 commits that only those branches held | [issuecomment-7893450708.md L5, L7](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/branch-census/issuecomment-7893450708.md) |
| the evidence that records cite holds 0.7 MB without its `run.py` and `research/*.md` files, and `docs/decisions/` holds 1.2 MB | [issuecomment-7894316538.md L19, L22](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/evidence-home-decision/issuecomment-7894316538.md) |
| of 234 copies, `typos --write-changes`, `end-of-file-fixer` and `trailing-whitespace` changed 13, and `editorconfig-checker` refused 155 | [issuecomment-7896022989.md L151, L155, L180-L181](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/hook-exclusion-probe/issuecomment-7896022989.md) |
| `lint:links` refused 42 links inside the copies of 3 records | [issuecomment-7896022989.md L10](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/hook-exclusion-probe/issuecomment-7896022989.md) |
| 211 of 226 links to a copy sat in a fact row, and 18 of those 198 rows linked an issue or a pull request | [issuecomment-7909773759.md L25](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/evidence-layout-decision/issuecomment-7909773759.md) |
| the copies sat 0 to 7 folders below the folder of their record, under 14 top-level names, and flat, 25 of them shared 10 names | [issuecomment-7909773759.md L28-L29](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/evidence-layout-decision/issuecomment-7909773759.md) |
| 461 links to 236 comments sat in 105 records, and 383 of them sat in a table row | [issuecomment-7929211083.md L9](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/comment-link-probe/issuecomment-7929211083.md) |
| records gained 112 links to a comment in 8 days: 349 at `0c7fc264`, and 461 at `f8bf0c3b` | [issuecomment-7929211083.md L9](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/comment-link-probe/issuecomment-7929211083.md) |
| 301 comments and issue bodies hold the facts that records cite, in 2,251,743 bytes, and the parts that back the claims hold 346,922 bytes | [issuecomment-7924700652.md L15-L16](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/copy-version-decision/issuecomment-7924700652.md) |
| 64 of those parts back only part of their claim, and 9 need another source | [issuecomment-7924700652.md L17](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/copy-version-decision/issuecomment-7924700652.md) |
| 3 issue bodies grew after the commit that added their link | [issuecomment-7924700652.md L28](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/copy-version-decision/issuecomment-7924700652.md) |
| 8 comments under the login of the person date from 2026-09-06 to 2026-09-09, and one of them says that agents shared the account then | [issuecomment-7921331868.md L13, L60](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/github-sources-research/issuecomment-7921331868.md) |
| 5 post passes backed 6 lines of records: 5 of the lines link a comment, and 1 links only a whole pull request | [issue-1717.md L13](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/post-pass-study/issue-1717.md), [issuecomment-7949989502.md L9-L10](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/post-pass-study/issuecomment-7949989502.md) |
| a command gives the fact of 2 of those lines: a `git grep` at a commit, and a `compile` on two versions of CPython | [issue-1717.md L17](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/post-pass-study/issue-1717.md), [issuecomment-7949989502.md L7](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/post-pass-study/issuecomment-7949989502.md) |
| the other 4 lines take the output of a run on a wheel, or the judgement of the pass, and no other source holds it | [issue-1717.md L18-L21](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/post-pass-study/issue-1717.md) |
| GitHub keeps the logs of a CI run in a public repository for 90 days at most | [Configuring the retention period in your repository](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/enabling-features-for-your-repository/managing-github-actions-settings-for-a-repository#configuring-the-retention-period-for-checks-workflow-runs-commit-statuses-artifacts-and-logs-in-your-repository) |

## Considered Options

- **A tag for each branch.** The architect rejected it, because it "implies these branches would need to live forever".
- **An issue comment.** It does not move with git to another host, and it sits apart from the record.
- **A copy inside the record.** It breaks [an artifact holds the minimum that conveys its point](an-artifact-holds-the-minimum-that-conveys-its-point.md), and the records grow.
- **A second repository.** It sits outside the review of purba, and apart from the record.
- **A folder for each record inside `docs/decisions/`.** The folders mix with the records, and `list:records` lists each entry of `docs/decisions/`.
- **A folder for each branch.** A deleted branch names it, and it sits apart from the record.
- **A copy of the whole folder that a record links.** It keeps code that can run again.
- **A header in each copy, or a `SOURCES` file in each folder.** A header changes the copy, and a JSON file takes no comment. A `SOURCES` file must agree with the records.
- **A copy of the cited lines, named for its lines.** A line number changes with time, as the architect said.
- **Each copy under the path it had at its commit.** The paths run deep, under many top-level names.
- **All copies flat in the folder of the record.** Names clash, and the files of different runs mix.
- **A `README.md` in each item.** It is a second list beside the record.
- **The captions under the facts of Context, or in Confirmation.** Under the facts, the new captions mix with the facts of the old template. Evidence is not a check.
- **An item named for its issue.** Record prose carries no issue number.
- **A copy of only the part of a comment that backs the claim.** Some parts back only part of their claim, and a whole comment keeps the lines that a count reads.
- **A copy of the whole issue.** It adds comments that no record cites.
- **A copy of a comment as it reads now.** It puts words in the copy that the writer of the record never read.
- **The JSON that the API of GitHub serves.** It holds the body on one line, so no link can name a line in it.
- **A link to GitHub beside the copy.** It doubles each source, and it dies on a move to another host.
- **A name in words for each copy of a comment.** A writer must choose each name, and the address must then sit somewhere else.
- **An item for each comment, or one for each record.** The first splits one thread into many folders. The second mixes the questions of many issues, so its caption cannot say what it is.
- **Link text that names the issue or a commit.** The caption already names the issue. No commit holds a comment.
- **A caption that links each comment, or names the issue with no link.** The first would need an exception in the check for Evidence. The second would give the reader no link.
- **The login of the author in a caption, or no author.** Agents shared the login of the person, and a record must tell the words of the person from those of an agent.
- **A caption with no date.** The version of a copy would show only in the history of the line that links it.
- **A check on links to a comment alone.** A new link to a CI run would pass, and GitHub deletes its log.
- **A rule in the template alone.** Records gained links to a comment faster than a writer copies them.
- **A check that reads only the lines that a change adds.** A moved line counts as added.
- **A check that starts once each comment has a copy.** Until then, each week adds more links to copy.
- **A copy of each post pass that a record cites.** A post pass helps only the review of its pull request. A line or a command gives some of its facts again.
- **No copy of a post pass.** Some lines of records take a fact that only a post pass holds.
- **A command at a fixed commit in place of the pass.** A run on the wheel of a commit is a command at a fixed commit too, and only its pass holds its output.

## Decision Outcome

**Reach:** `docs/evidence/**` `docs/decisions/*.md` `/.config/records-that-link-a-comment` `/prek.toml` `/.editorconfig` `/.config/mise.toml` `/.config/readers` `/pyproject.toml` `scripts/check-links.sh` `scripts/test/check-links.bats` `scripts/check-records.sh` `scripts/check-prose/check-prose.rs` `scripts/test/check-records.bats` `/.config/gates` `.github/workflows/ci.yml` `.github/workflows/cargo-scripts.yml`

**Area:** writing

**A record keeps a whole copy of the [evidence](../../CONTEXT.md#evidence) it cites in `docs/evidence/<record>/<item>/`, and captions each item in its last section.**
The copy moves with git to another host, and sits beside the record that cites it.
So a record whose fact rows link only copies keeps its evidence without the branch or GitHub, and [the branch can go](a-prototypes-branch-goes-when-its-map-closes.md#decision-outcome).

**The register of `docs/evidence/`.**
[A register belongs to one location](a-register-belongs-to-one-location.md#confirmation) names this record as the register of `docs/evidence/`.

| what | how it is written |
|---|---|
| a folder | one for each record that cites evidence, with the name of the record's file |
| an item | a folder in the folder of its record for each run, research or cited issue, named for what it shows, as `blind-rating` |
| a copy | a whole file byte for byte, with its own name, in the folder of its item |
| a copy of a comment or an issue body | the Markdown body of the whole comment or issue body that holds the fact, as it read at the commit that added the link, byte for byte |
| the name of a copy of a comment or an issue body | the address of its source, as `issuecomment-<id>.md`, `discussion_r<id>.md`, `commitcomment-<id>.md`, `issue-<n>.md` or `pull-<n>.md` |
| a comment that the cited lines need | a copy in the same item, when no line of the record links it |
| a link to a folder | each file in the folder that is not a `*.py` or `*.sh` script, in one item |
| the origin of a copy | the link text in the record names the file, the lines or the heading, and the commit, as in `[seed.py L46-L53 at e8d1d888]` |
| the origin of a copy of a CI log | the link text names the file, the lines, the CI run and the job, as in `[13_Quality.txt L325 in run 43061327780, job 130664524063]` |
| the origin of a copy of a comment or an issue body | the link text names only the file and the lines, as in `[issuecomment-7921331868.md L3-L9]`, because the name holds the address |
| a heading that a link names | the link to the copy of the whole file keeps it |
| a caption | one line for each item in `## Evidence`, the last section of the record: a bold link to the folder of the item, then what the item is and how it was made |
| a caption of an item from GitHub | it links the issue by its title, names the role of the author of each comment or issue body, and says "as it read on" the date of the version in the copy |
| a header or a note in a copy | none |

A file that two records cite gets a copy in the folder of each.
git stores the same content once.
A copy serves the readers of the record that cites it, so `.config/readers` binds `docs/evidence/**` to the architect, as it binds `docs/decisions/**`.

**A fact row links the lines that back the fact, and a caption says what the whole item is.**
A row that cites a comment, an issue body or a CI log links its copy, and no link to GitHub stays beside it.
[A decision record is rewritten, not amended](a-record-is-rewritten-not-amended.md#decision-outcome) names Evidence as the last section.

**A record links past a post pass where a line or a command decides its fact.**
A [post pass](../../CONTEXT.md#post-pass) helps only the review of its pull request.
Where a line at a commit decides a fact that a record takes from a post pass, the record links that line.
Where a command of one line decides it, the record shows the command, its output, and the commit or the version it ran on.
Either way, the record links no copy of the pass.
Where the pass holds the only evidence, as the output of a run or its own judgement, the record links a copy of the pass.

**No hook changes a copy, and no lint reads a link in one.**
`typos --write-changes`, `trailing-whitespace`, `end-of-file-fixer`, `shfmt`, `shellcheck` and `lint:links` leave out `docs/evidence/`, and `editorconfig-checker` checks no rule in it.
Each other builtin hook that reads a file still reads each copy of the kind it checks.
So `detect-private-key` refuses a copy that holds a private key, and `check-added-large-files` refuses a large one.
A copy is an exception to [a gate owns the mechanical standard](a-gate-owns-the-mechanical.md#decision-outcome).
It is also an exception to [the glossary stays open, and a gate rewrites each word it avoids](the-glossary-stays-open-and-a-gate-rewrites-each-word-it-avoids.md#decision-outcome).

**`lint:records` refuses a link in a record to a commit that `main` does not hold.**
So a record cites what `main` keeps, or a copy of it.
Two links keep their SHA link, and the check names each.
The folder `research/macos-start/zygote` at `eff7a9d` holds only scripts, so a copy of it holds no file.
A record cites `de826d50` as the commit of the wheel that a probe ran on, and cites no file in it.
`typos` reads no commit in the text of a link, because a short SHA can hold a word that it refuses.

**`lint:records` refuses a link in a record to a comment or a CI run on GitHub.**
A link to a whole issue or pull request passes.
No pattern tells a link to the issue that decided a choice from one that cites a measurement.
The links in the rerun column of [a link whose server does not answer passes the link gate with a warning](a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning.md) keep their link to a CI run, and the check names each.
A record that `.config/records-that-link-a-comment` names may still link a comment, until a change copies each comment it links.
The check refuses a line of that list whose record links no comment, so a record leaves the list once a change copies its comments.

**Downside:**

- **A copy that a later change removes stays in each full clone.** The history of `main` grows with each copy.
- **A link inside a copy can die, and nothing reports it.** `lint:links` leaves the copies out.
- **A writer names each item and writes each caption.** No command checks that a name says what its item shows, that a caption is true, or that it names the right role.
- **A writer copies a cited script whole.** Its copy holds code that can run again, which a link to a folder avoids.
- **Each CI job that runs `lint:records` fetches the whole history.** The check must see each commit of `main`.
- **A link to a whole issue that cites a measurement passes the check.** A reviewer judges each one.
- **A record on the list can still gain a link to a comment.** The change that copies its comments copies that one too.
- **A change can add a line to the list.** No check compares the list with the list on `main`.
- **A form of address that the check does not name passes.** `scripts/check-records.sh` names each form that it refuses.
- **The link to the issue in a caption dies on a move to another host.** The copy stays.
- **No check tells a post pass from another comment.** A reviewer judges whether a line or a command decides each fact that a record takes from a post pass.

## Confirmation

`prek.toml` and `.config/mise.toml` leave `docs/evidence/` out of each hook that changes a copy, and out of `shellcheck`.
`.editorconfig` sets no rule of style in it.
`scripts/check-links.sh` leaves it out, and `scripts/test/check-links.bats` checks that.

`scripts/check-records.sh` refuses a copy outside the folder of an item, an item that no caption links, and a caption that links no copy.
It also refuses a record that links a copy and does not end with Evidence.
`scripts/test/check-records.bats` checks each refusal.
`.config/gates` starts `lint:records` when a pull request changes `docs/evidence/`.

`scripts/check-records.sh` refuses a link in a record to a commit that `main` does not hold, except the two links above, and `scripts/test/check-records.bats` checks that.

`scripts/check-records.sh` refuses a link in a record to a comment or a CI run on GitHub, except the links of the rerun column above.
A record on the list may still link a comment.
The check also refuses a line of the list whose record links no comment, and `scripts/test/check-records.bats` checks each refusal.

## Evidence

- **[branch-census](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/branch-census/).** The agent's resolution of [What do purba's prototype and research branches hold, and what cites each one?](https://github.com/kalonji-tools/purba/issues/1648), as it read on 2026-12-20. It sizes the files of the 186 branches, and counts the cited commits that only a side branch holds.
- **[evidence-home-decision](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/evidence-home-decision/).** The agent's resolution of [Which home keeps the evidence that a record cites?](https://github.com/kalonji-tools/purba/issues/1653), as it read on 2026-12-20. Its probe sizes the 99 files that records cite at commits that only side branches hold.
- **[hook-exclusion-probe](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/hook-exclusion-probe/).** The agent's probe of the spec on [A record opens `docs/evidence/`, `CONTEXT.md` defines evidence, and no hook changes a copy](https://github.com/kalonji-tools/purba/issues/1656), and its replacement of four claims after a post pass, as it read on 2026-12-20. It runs the hooks and the lints on 234 copies, with no exclude and then with the spec's excludes.
- **[evidence-layout-decision](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/evidence-layout-decision/).** The agent's resolution of [Which template and folder hierarchy does the evidence in `docs/evidence/` follow?](https://github.com/kalonji-tools/purba/issues/1666), as it read on 2026-12-21. Its probe counts the links, the items and the folders of the 142 copies at the head of the pull request that moved them.
- **[comment-link-probe](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/comment-link-probe/).** The agent's probe on the pull request [docs: refuse a link in a record to a comment or a CI run](https://github.com/kalonji-tools/purba/pull/1712), as it read on 2026-12-21. It counts the links from records to a comment at two commits, 7 days and 22 hours apart.
- **[copy-version-decision](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/copy-version-decision/).** The agent's resolution of [What does the copy of a GitHub source keep: the whole source or the part that backs the claim, and as it read when the record cited it or as it reads now?](https://github.com/kalonji-tools/purba/issues/1697), as it read on 2026-12-21. It counts the bytes of 301 comments and issue bodies, whole and in the spans that back the claims.
- **[github-sources-research](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/github-sources-research/).** The findings of the agent's research on [What does each GitHub source that a record cites hold, and which part of it backs the claim?](https://github.com/kalonji-tools/purba/issues/1695), as they read on 2026-12-21. They count the author, the size and the edits of each of the 236 comments that records link.
- **[post-pass-study](../evidence/a-record-keeps-a-copy-of-the-evidence-it-cites/post-pass-study/).** The agent's study on [A record links past a post pass where a line or a command decides its fact](https://github.com/kalonji-tools/purba/issues/1717), and the agent's comment that adds one more post pass, as they read on 2026-12-22. The study sorts each comment that records linked at `dfe8fd78` by its first heading.
