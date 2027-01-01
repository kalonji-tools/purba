# Contributing to purba

## Before you start

**Any open issue that nobody works on is open to you,** unless its text says
otherwise. Write a comment on it that says you take it, so that everyone else
knows. A maintainer then assigns it to you.

**An issue has an agreed spec when GitHub shows its type:** Task, Bug or Feature.
A spec says what the change must do, and what it leaves out. It is the body of the
issue, or a comment on it.
[These issues have an agreed spec, and nobody is assigned to them](https://github.com/kalonji-tools/purba/issues?q=is%3Aissue%20is%3Aopen%20type%3ATask%2CBug%2CFeature%20no%3Aassignee%20-is%3Ablocked).

**A [repair](CONTEXT.md#repair) needs no spec.** It restores what a
[decision record](docs/README.md), a spec or a [gate](CONTEXT.md#gate) already
requires.

**If the issue has no type, propose a spec in a comment on it.** If there is no
issue yet, open one first. Tag a maintainer in that comment, `@snregales`, so that
we see it. We answer within 3 days. Once we agree on the spec, a maintainer sets the
type, and then you open the pull request. Three lines can be enough. This spec is for
the workflow that publishes a release:

> **Changes:** Publish fails, and says why, when the commit of a tag is not on `main`.
>
> **Stays:** a dispatch on a branch still builds and checks.
>
> **Not doing:** a tag that carries an edited `publish.yml`.

**Every pull request names its issue,** on the first line of its description, as
`Closes #12`. From a fork, purba cannot carry your work in without that line.

**Nobody has to approve your implementation plan.** It says how you build the
change. You write it in the pull request, under the heading "Implementation plan",
for the reviewer, and for whoever later fixes or maintains the code.

**Open the pull request as a draft, and run `mise run check` before you mark it
ready for review.** [The README](README.md#prerequisites) says what to install. With
the GitHub CLI, run `GITHUB_TOKEN=$(gh auth token) mise run check`, because a rate
limit of GitHub can fail the command without a token.

**Write the subject of each commit, the first line of its message, like
`fix: stop the run at the first error (#12)`.** It starts with a kind of change, such
as `fix`, `feat`, `docs` or `ci`, and a lower-case letter follows the colon. It has at
most 72 characters. It ends with the number of the issue, with no `.`, `!` or `?`
before it. `mise x -- prek install` makes git check this at each commit. On the pull
request, the check `Subject` turns red and names each commit to fix. It does not block
the merge by itself.

**If you work from a fork, the check `fork` on your pull request is always red.**
[How your work reaches `main`](#how-your-work-reaches-main) says why, and how a
maintainer carries your commits in.

## What your sign-off certifies

Every commit you submit carries a `Signed-off-by:` trailer.

It certifies the [Developer Certificate of Origin, version 1.1](https://developercertificate.org/).

The version is named on purpose. A sign-off certifies the text as it stood
when it was written, so naming the version keeps that unambiguous if a later
one is ever published.

**If you write your own commits**, add it as you go with `git commit -s`.

**If an agent writes them for you**, it cannot add this trailer, so you add it
to the whole branch yourself once your reviewer is satisfied, and before the merge:

```
mise run sign-off
```

It lists every commit it will sign and who wrote each one, and signs them once
you agree. Nothing is signed if you do not, or if no terminal is attached. A
machine never writes this trailer, and whether a person is present is the one
part of that rule a file here can test.

It replays your branch on a copy before it asks, so a branch purba cannot
replay is refused and left where it is. The three shapes it refuses are named
under *What refuses your branch* below.

The list is measured from `origin/main`. Name another base when your pull
request targets one, with `mise run sign-off origin/<branch>`. Measured from a
base your pull request does not target, the range reaches back past that
branch and offers you commits somebody else wrote.

Running it again adds nothing. `git commit -s` on its own would: it adds a
trailer whenever the sign-off is not the last one, and purba writes its own
trailer after yours.

Either way the name and address come from your committer identity.
`user.name` and `user.email` set that identity unless you override them, so
check it before you start. A sign-off names a person who can be reached.

purba replaces the committer field on the way to `main`. Your sign-off is not
touched, so the address you sign with is the one that lasts.

No workflow writes this trailer for you, with one exception. GitHub adds it to
a commit you make in its web interface, because this repository asks it to. It
tells you so before you commit, so the act is still yours.

Everywhere else it certifies something only you know, and it is written at the
moment it becomes true.

A branch that reaches the merge without it is refused, and the refusal names the
commits that lack it.

## If a machine helped

State it, in the same commit, with an `Assisted-by:` trailer.

```
Assisted-by: AGENT:MODEL [TOOL] [TOOL]
```

Write the real names, for example `Assisted-by: Claude:claude-opus-5-6`. The line
stands at the end of the message, with no bullet before it.

The optional bracketed entries name specialised analysis tools, such as a
linter or a static analyser, that contributed to the change.

Disclosure and certification are different statements and neither replaces the
other. A machine cannot hold a right to submit anything, so a machine never
writes a `Signed-off-by:` trailer. You remain answerable for a contribution a
machine helped you write, on exactly the terms above.

## What purba records on its side

You certify the origin of your contribution. purba records that it accepted
it, and does so in two places.

| record | where |
|---|---|
| the person who accepted the change into `main` | an `Accepted-by:` trailer on every commit |
| the approval that released it | the pull request |

Both are purba's to write. Neither is yours to supply.

A workflow writes the trailer from the approval, so it cannot disagree with
the approval it reports. It rewrites your commits to add it, which is why the
branch you pushed and the branch that merges have different SHAs.

## How much to write

What you submit holds the minimum that conveys its point.

A table, a list or a diagram is admissible wherever it carries the point. A
long page whose every element carries the point passes. A short one carrying a
sentence nobody needs does not. The test is what the material is for and never
how much of it there is.

What your session leaves behind does not enter what you submit. The approaches
you discarded, the edits you made on the way and the order you worked in stay
where they happened, unless your reader needs them to understand the result.

Both are judgements. Nothing here decides them and a reviewer reads for them.

The full statement, and the categories a review has already named, are in
[an artifact holds the minimum that conveys its point](docs/decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md).

In a decision record, a diagram, a formula or a plot is a fence that GitHub
renders from its source:
[a figure in a record is a fence GitHub renders](docs/decisions/a-figure-in-a-record-is-a-fence-github-renders.md).

## Where a tool's configuration goes

Configuration files crowd the project root, so purba places them by a
hierarchy of three locations. A tool's configuration goes in the first one
the tool reads with no flag and no environment variable: `.config/`, then
`pyproject.toml`, then the root. A Rust tool that reads `.cargo/` keeps its
configuration there.

Nothing refuses a file in the wrong place, and a reviewer reads for it. The
rule and its reasons are in
[configuration takes the first location its tool reads](docs/decisions/configuration-takes-the-first-location-its-tool-reads.md).

## How your work reaches `main`

If you can push to this repository, you push a branch here and your pull
request merges. Everything above applies to it unchanged.

If you work from a fork, your pull request is a proposal. It does not merge.

A workflow here holds a read-only token on a pull request from a fork, so it
cannot write purba's side of the record onto a branch that lives on your
account. It also refuses such a pull request outright, before it reads
anything, so the refusal does not depend on what that token allows. purba
carries your work in instead.

A maintainer copies your commits to a branch in this repository and opens a
pull request for it. That branch is what gets reviewed and what merges.

Your commits are not changed on the way. The author field stays yours and so
does your `Signed-off-by:` trailer. `Accepted-by:` is written on purba's
branch and never on yours.

A maintainer closes your pull request once the work has merged, and names the
branch that carried it.

### What refuses your branch

These rules apply to the branch that merges, whichever path carried it.

One approving review from an account with write access releases it. A code
owner must also approve it where `.github/CODEOWNERS` covers a path that it
changes. That file names `/docs/decisions/`, `/docs/README.md`, `/.github/`,
`/scripts/`, `/.config/` and `/.cargo/`.

Every review conversation must be resolved. A push that changes the tree
dismisses an approval already given, so an approval follows the code rather
than the branch.

`main` requires one check, `Sign-off`, and it counts only when the App
`purba-sign` reports it. purba signs no branch while `CI` is red, so `CI`
stops a merge through `Sign-off`. `CI` is the last job of
`.github/workflows/ci.yml`, and it is red while a job it requires is red.

`Quality` refuses a lint, a formatting difference, a broken decision
record, a dead link, a broken link in the Rust documentation,
an action a workflow names by a tag and a dependency whose licence is not on
the allowlist. `Quality` reads each link in a file your branch changes on the
network. A link that does not reach its target as written refuses your
branch. A link whose server does not answer in time, or answers 503 or 429,
passes, and a warning names it. `Quality` runs a lint only when your branch
changes a path that the lint reads. A lint in the lane `always` of
`.config/lanes`, or one that file does not name, runs on every branch. A notice
names each lane that started.
The jobs `rust` and `wheel` refuse a failing Rust test, a failing example in
the Rust documentation, and a wheel that does not build or does not load, on
Linux, on every Python purba supports. They also refuse a
failing end-to-end test. They run unless `.config/gates` on `main` marks every
path your branch changes `-build`, so a new mark takes effect once it merges.
`Sign-off` records that purba accepted the branch. Your branch need not be
current with `main` (`strict_required_status_checks_policy` is off). GitHub
replays its commits onto `main` when it merges, and a conflict refuses the
merge. `CI` also runs on each push to `main`, so a break that two branches
make only together shows there.

`Scripts` refuses a failing test of purba's own scripts, or of a cargo script.
It runs unless `.config/gates` on `main` marks every path your
branch changes `-scripts`. A red `Scripts` turns `CI` red.

No job of `CI` runs on macOS. The daily check, `.github/workflows/daily.yml`,
runs the lint, the tests of the scripts, the Rust tests and the wheel on macOS,
on `main`, once a day. It refuses no merge. When it fails, it opens the issue
"The daily check failed", or comments on it.

To run the same jobs on a branch before it merges, for example when it repairs a
failure on macOS, bring the branch current with `main`, and start them by hand:

```sh
gh workflow run daily.yml --ref <branch>
```

You need write access, and the branch must be in this repository. The run opens
no issue, and comments on none. GitHub takes `daily.yml` from the branch, so a
branch older than this rule can still report a red run as a break of `main`.

When a conflict refuses the merge, bring your branch current by replaying your
commits onto the base, not by merging the base into them. Every branch in this repository refuses a merge commit. purba
refuses one on a fork too, and the `Origin` check names it. Update with a
rebase.

`Sign-off` arrives after the other checks rather than with them. purba signs a
pull request into `main` when `CI` turns green, if an approval from a person
whose account has write access stands. A pull request into another branch gets
no `Sign-off`. An approval starts nothing by itself. A move of the base of a
pull request to `main` starts nothing either. Where an approval from a person
whose account has write access stands, the gates are green and `Sign-off` is
absent, close the pull request and reopen it. One of these may be the cause:

- The approval came after `CI` finished.
- The base moved to `main` after `CI` finished.
- purba read the last gate before GitHub reported its verdict.
- GitHub could not write `Sign-off`. A red `Carry` says so, unless GitHub
  could not write that either.

Where purba refuses your branch instead, `Sign-off` turns red and names what
it found. It is written before anything on your branch is rewritten, so the
branch you are looking at is the branch the refusal is about.

purba replays your branch onto its base to write its `Accepted-by:` trailer,
so every commit on the branch must survive that replay. Three kinds do not:

- a commit that replays empty
- a commit that no longer applies where the replay puts it
- a merge commit that made a change of its own, because the replay flattens
  the merge and the changes made in it are lost

A `Replay` check reports this once your pull request is open, and the refusal
names what it found.

`CI` needs nothing from you after the approval. Once `CI` is green and the
approval stands, purba rewrites your commits and pushes them. GitHub creates
the checks on that new commit without running them. A workflow here carries
each verdict across, because the rewrite edits commit messages, and purba
refuses any branch whose replay would change your content.

The runs GitHub holds on that commit carry no jobs, and a run with no jobs
reports no check, so nothing waits on them. The pull request offers to approve
them anyway, and marks that offer with a warning.

The merge is a rebase. Squash and merge commits are both off, so your commits
land one at a time and each message survives as you wrote it.

`main` keeps a linear history. It refuses a force push, and it cannot be
deleted. Every other branch in this repository refuses a merge commit.

If this is your first contribution here, GitHub holds your workflow run until
a maintainer approves it, and no check reports before that.

These rules live in the repository's settings and not in a file here, so read
them back rather than trusting this section:

```
gh api repos/kalonji-tools/purba/rules/branches/main
gh api repos/kalonji-tools/purba/rules/branches/<your branch>
```

These calls need no token, because this repository is public.
