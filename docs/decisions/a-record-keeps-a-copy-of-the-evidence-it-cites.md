# A record keeps a copy of the evidence it cites

## Context and Problem Statement

A prototype or a research left its results on a branch that never merged.
A record cited a result by a link to a commit on that branch.
So no branch could go, and the branches grew in number.

| fact | source |
|---|---|
| `origin` held 186 branches beside `main`, and 48 records cited 77 commits that only those branches held | [What do purba's prototype and research branches hold, and what cites each one?](https://github.com/kalonji-tools/purba/issues/1648#issuecomment-7893450708) |
| the evidence that records cite holds 0.7 MB without its `run.py` and `research/*.md` files, and `docs/decisions/` holds 1.2 MB | [Which home keeps the evidence that a record cites?](https://github.com/kalonji-tools/purba/issues/1653#issuecomment-7894316538) |
| of 234 copies, `typos --write-changes`, `end-of-file-fixer` and `trailing-whitespace` changed 13, and `editorconfig-checker` refused 155 | [A record opens `docs/evidence/`, `CONTEXT.md` defines evidence, and no hook changes a copy](https://github.com/kalonji-tools/purba/issues/1656#issuecomment-7896022989) |
| `lint:links` refused 42 links inside the copies of 3 records | the same |
| 211 of 226 links to a copy sat in a fact row, and 18 of those 198 rows linked an issue or a pull request | [Which template and folder hierarchy does the evidence in `docs/evidence/` follow?](https://github.com/kalonji-tools/purba/issues/1666#issuecomment-7909773759) |
| the copies sat 0 to 7 folders below the folder of their record, under 14 top-level names, and flat, 25 of them shared 10 names | the same |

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

## Decision Outcome

**Reach:** `docs/evidence/**` `docs/decisions/*.md` `/prek.toml` `/.editorconfig` `/.config/mise.toml` `/.config/readers` `/pyproject.toml` `scripts/check-links.sh` `scripts/test/check-links.bats` `scripts/check-records.sh` `scripts/check-prose/check-prose.rs` `scripts/test/check-records.bats` `/.config/gates` `.github/workflows/ci.yml` `.github/workflows/cargo-scripts.yml`

**Area:** writing

**A record keeps a whole copy of each file it cites in `docs/evidence/<record>/<item>/`, and captions each item in its last section.**
The copy moves with git to another host, and sits beside the record that cites it.
So no record needs the branch, and [the branch can go](a-prototypes-branch-goes-when-its-map-closes.md#decision-outcome).

**The register of `docs/evidence/`.**
[A register belongs to one location](a-register-belongs-to-one-location.md#confirmation) names this record as the register of `docs/evidence/`.

| what | how it is written |
|---|---|
| a folder | one for each record that cites evidence, with the name of the record's file |
| an item | a folder in the folder of its record for each run or research, named for what it shows, as `blind-rating` |
| a copy | a whole file byte for byte, with its own name, in the folder of its item |
| a link to a folder | each file in the folder that is not a `*.py` or `*.sh` script, in one item |
| the origin of a copy | the link text in the record names the file, the lines or the heading, and the commit, as in `[seed.py L46-L53 at e8d1d888]` |
| a heading that a link names | the link to the copy of the whole file keeps it |
| a caption | one line for each item in `## Evidence`, the last section of the record: a bold link to the folder of the item, then what the item is and how it was made |
| a header or a note in a copy | none |

A file that two records cite gets a copy in the folder of each.
git stores the same content once.
A copy serves the readers of the record that cites it, so `.config/readers` binds `docs/evidence/**` to the architect, as it binds `docs/decisions/**`.

**A fact row links the lines that back the fact, and a caption says what the whole item is.**
[A decision record is rewritten, not amended](a-record-is-rewritten-not-amended.md#decision-outcome) names Evidence as the last section.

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

**Downside:**

- **A copy that a later change removes stays in each full clone.** The history of `main` grows with each copy.
- **A link inside a copy can die, and nothing reports it.** `lint:links` leaves the copies out.
- **A writer names each item and writes each caption.** No command checks that a name says what its item shows, or that a caption is true.
- **A writer copies a cited script whole.** Its copy holds code that can run again, which a link to a folder avoids.
- **Each CI job that runs `lint:records` fetches the whole history.** The check must see each commit of `main`.

## Confirmation

`prek.toml` and `.config/mise.toml` leave `docs/evidence/` out of each hook that changes a copy, and out of `shellcheck`.
`.editorconfig` sets no rule of style in it.
`scripts/check-links.sh` leaves it out, and `scripts/test/check-links.bats` checks that.

`scripts/check-records.sh` refuses a copy outside the folder of an item, an item that no caption links, and a caption that links no copy.
It also refuses a record that links a copy and does not end with Evidence.
`scripts/test/check-records.bats` checks each refusal.
`.config/gates` starts `lint:records` when a pull request changes `docs/evidence/`.

`scripts/check-records.sh` refuses a link in a record to a commit that `main` does not hold, except the two links above, and `scripts/test/check-records.bats` checks that.
