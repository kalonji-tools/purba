## Resolved

The person agreed four answers on 2026-12-20.

1. **Only a prototype pushes a branch.** A research posts its findings to its issue and pushes no branch. A prototype pushes `proto/<issue>-<slug>`, so that a link in an issue opens it. The pull request of a record copies each result and excerpt that the record cites into `docs/evidence/<record>/`.
2. **The branch of a prototype is deleted when its map closes.** When its issue has no map, the branch is deleted when that issue closes. The closer of the map, or of the issue, deletes it.
3. **The record that opens `docs/evidence/` also states this rule, and `AGENTS.md` links it.** [A record opens `docs/evidence/`, `CONTEXT.md` defines evidence, and no hook changes a copy](https://github.com/kalonji-tools/purba/issues/1656) carries both, and its pull request closes this issue too. "[A rule somebody acts on lands in a tracked file before its issue closes](https://github.com/kalonji-tools/purba/blob/4fc8e3626f0e3c7c384058e67e29cd28e43b83da/docs/decisions/a-change-is-specified-before-it-is-built.md?plain=1#L68)", so this issue stays open until then.
4. **`lint:records` refuses a link in a record to a commit that `main` does not hold.** The pull request of the move adds the check. It runs red before the copies and green after them. It names the two links that keep their SHA link as exceptions. "[A gate owns every standard a reviewer would otherwise state by hand](https://github.com/kalonji-tools/purba/blob/4fc8e3626f0e3c7c384058e67e29cd28e43b83da/docs/decisions/a-gate-owns-the-mechanical.md?plain=1#L29)."

**What comes with it.** These are not choices.

- The name of the branch of a prototype starts with `proto/<issue>-`, so that the closer of a map finds the branch of each child. On `4fc8e362`, 17 `proto/` branches have no number in their name.
- Each delete first posts the name and the tip SHA of the branch, as its undo ([How does the evidence that records cite move to `docs/evidence/<record>/`, and when is each of the 186 side branches deleted?](https://github.com/kalonji-tools/purba/issues/1654#issuecomment-7894650398), answer 4).
- A line in `AGENTS.md` wins over the text of a skill. The prototype skill says "a throwaway branch, out of main", and the wayfinder skill says "a throwaway `research/<name>` branch".
- The 186 side branches on `4fc8e362` go in the two waves: [The side branches that hold no commit a record cites are deleted](https://github.com/kalonji-tools/purba/issues/1658) and [The side branches whose evidence moved to `docs/evidence/` are deleted](https://github.com/kalonji-tools/purba/issues/1659). Each wave runs its probe again on its day, so a branch made before this rule lands goes in a wave.
- A record that cites a prototype after its branch is deleted copies from the commit by its SHA. A commit on no ref opens today, but nothing promises that it will ([Where can a file that purba cites as evidence live so that it outlives the branch that made it, and what does each place keep?](https://github.com/kalonji-tools/purba/issues/1649#issuecomment-7893356865)).
- The lint job fetches 2 commits for a pull request ([`ci.yml` L163](https://github.com/kalonji-tools/purba/blob/4fc8e3626f0e3c7c384058e67e29cd28e43b83da/.github/workflows/ci.yml#L163)). The check needs the history of `main`.
- The open-folder issue adds a line to `AGENTS.md` that tells a record to copy what it cites. The move removes that line, because "[a line leaves when a gate takes its rule](https://github.com/kalonji-tools/purba/blob/4fc8e3626f0e3c7c384058e67e29cd28e43b83da/AGENTS.md?plain=1#L95)".

**Facts.** The probe ran on `origin/main` at `4fc8e362`. Its commands are below.

- `origin` holds 186 side branches: 112 `proto/`, 66 `research/`, 4 `proto-*`, 3 `prototype/` and 1 `feat/`. Their tips date from September (8), October (31), November (91) and December (56).
- 35 side branches hold a prototype that a record cites, and name an issue. A cited commit counts for the branch that holds it with the fewest commits beyond `main`.
  - For 14, the record landed before the issue closed. For 13 of them, it landed 3 seconds or less before the close.
  - For 17, the record landed within 18 hours after the issue closed.
  - For 4, the record landed between 24 hours and 28 days after.
- 24 of those 35 issues have a map. For 23, the record landed before the map closed. The record that cites the prototype of [What is the Python form of an experiment?](https://github.com/kalonji-tools/purba/issues/967) landed more than 23 days after its map closed.
- So for 21 of the 35, the record copies from a commit on no ref when the branch goes with its issue. For 8, it does when the branch goes with its map. For 0, it does with a sweep 30 days after the issue closes.
- 70 side branches own a cited commit. 60 of them are cited by one record.
- 92 records hold 501 links that pin a SHA. 273 point to a commit that `main` holds, and 228 to a commit that it does not. This matcher counts each link. The matcher of the move counted 219 citations.

**Considered and not taken.**

- A prototype stays on one machine and pushes no branch. Not taken: a link in an issue answers 404 from the first day, and the person cannot open the prototype.
- The own pull request of a prototype copies it to `docs/evidence/`. Not taken: it keeps code that can run again on `main`, and each prototype costs a post pass of about 140k tokens.
- The branch is deleted when its issue closes. Not taken: 21 of 35 records copy from a commit on no ref.
- A job deletes the branch 30 days after its issue closes. Not taken: the job needs the power to delete a branch.
- This issue gets its own pull request and a second record. Not taken: one more post pass of about 140k tokens.
- This issue closes now, and a task lands the rule. Not taken: a rule that somebody acts on lands in a tracked file before its issue closes.
- `AGENTS.md` states that a record links a copy, and the reviewer checks it. Not taken: a gate owns each standard that a reviewer would otherwise state by hand.
- The check gets its own issue after the move. Not taken: one more pull request and one more post pass.

**Issues changed.**

- [A record opens `docs/evidence/`, `CONTEXT.md` defines evidence, and no hook changes a copy](https://github.com/kalonji-tools/purba/issues/1656) also states the rule for a new branch, and adds its lines to `AGENTS.md`. Its pull request closes this issue.
- [The evidence that records cite moves to `docs/evidence/<record>/`, and each record links its copy](https://github.com/kalonji-tools/purba/issues/1657) also adds the check to `lint:records`.

<details><summary>The probe</summary>

```bash
git fetch --prune origin && git rev-parse origin/main    # 4fc8e3626f0e3c7c384058e67e29cd28e43b83da
# the side branches, their prefix and the date of their tip
git for-each-ref refs/remotes/origin --format='%(refname:lstrip=3) %(committerdate:short)' | grep -v -E '^(main|HEAD) '
# each record link that pins a SHA, and whether main holds its commit
git grep -h -o -I -E 'https://github\.com/kalonji-tools/purba/(blob|tree|commit)/[0-9a-f]{7,40}' origin/main -- 'docs/decisions/*.md'
git merge-base --is-ancestor <sha> origin/main
# the branches that hold a cited commit; the one with the fewest commits beyond main owns it
git for-each-ref --contains <sha> refs/remotes/origin --format='%(refname:lstrip=3)'
git rev-list --count origin/main..origin/<branch>
# when main first cited the commit
git log --reverse --format=%cI -S<sha> origin/main -- docs/decisions
# when the issue named by the branch closed, and its map
gh issue view <n> --json closedAt
gh api repos/kalonji-tools/purba/issues/<n>/parent --jq '.number, .closed_at'
```

</details>

Assisted-by: Claude:claude-opus-5-5
