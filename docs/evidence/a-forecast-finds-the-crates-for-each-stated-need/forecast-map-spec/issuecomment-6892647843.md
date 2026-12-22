## Design spec

**A forecast finds the crates that could meet each stated need of a part not designed yet, and measures each by the criteria of [a crate joins when its relief exceeds its pain](https://github.com/kalonji-tools/purba/blob/af20414/docs/decisions/a-crate-joins-when-its-relief-exceeds-its-pain.md). An issue for each need vets the crates. When it concludes, it writes the need's shortlist.**

Each point comes from a closed issue of this map, except two, which the person decided on 2026-11-15 for this spec: the cut-off of a query, under **The forecast**, and the home of the rules, under **The records**.

```
  a PR adds a need line,          the design of a part starts
  or changes its words            │
  │                               ▼
  ▼                               mise run forecast --part <part>
  mise run forecast               │
  │                               │
  ├── reads each line with no `issue` and no shortlist entry,
  │   and each declined line
  ├── crates.io: keyword=<word>, top 20 by recent downloads, per word
  ├── drops each crate in `declined`
  ├── runs the checks, measures eight levels, computes `needs`
  │   with scripts/crate-pain.jq
  └── prints the body of one issue per need
                 │
                 ▼
        an entity opens the issue, and writes `issue` on the line
                 │
      ┌──────────┴───────────┐
      ▼ keeps ≥ 1 crate      ▼ declines each crate
  .config/shortlists.toml    declined = ["<crate>", …]
      │
      ▼ the build of the part closes
  the line and its entries leave
```

### The need register: `.config/needs.toml`

From [How does a record state a need of a part not designed yet, so that a script reads it?](https://github.com/kalonji-tools/purba/issues/996#issuecomment-6891765982) and [Where does the forecast write the shortlist, and what replaces the lines of the record that freeze it?](https://github.com/kalonji-tools/purba/issues/997#issuecomment-6892233365).

One TOML line for each need:

```toml
read-flags = { part = "command", need = "read the command's flags", words = ["args", "cli"], have = "pyo3 copies sys.argv, parsed by hand", stated = "https://github.com/kalonji-tools/purba/blob/2790c1e/CONTEXT.md#L181" }
```

| field | holds | required |
|---|---|---|
| the key | a slug that names the need, unique in the file | yes |
| `part` | a part of [the order of design](https://github.com/kalonji-tools/purba/blob/af20414/LANDSCAPE.md#the-order-of-design) | yes |
| `need` | the need, as one sentence | yes |
| `words` | crates.io keywords, at least one | yes |
| `have` | what std or a crate purba holds does, when it meets the need only partly | no |
| `stated` | a link to the line that states the need: a record, `LANDSCAPE.md`, `CONTEXT.md`, an issue or a comment | yes |
| `issue` | the link to the open issue that discusses the need | no |
| `declined` | the crates that an issue declined for the need | no |

- A need that a call to std or to a crate purba holds meets has no line.
- The register starts with 12 lines: S3, P1, C1, Sel1, Sel2, E1, D2, D3, D5, R1, R2 and Cmd1 of [`research/future-crates.md` § 1](https://github.com/kalonji-tools/purba/blob/8607015ff23c21b1c41fea9d17c6f693502f6679/research/future-crates.md#1-the-needs).
- A line leaves when the build of its part closes. Its entries in `.config/shortlists.toml` leave with it.
- A need that the design leaves open moves to the part that decides it, so its `part` changes.
- `.config/readers` gains an entry for the file.

| state | the line | what moves it on |
|---|---|---|
| new | no `issue`, no `declined`, no entry | the forecast runs, and an entity opens the issue |
| discussed | `issue = "<link>"` | the issue concludes |
| shortlisted | entries in `.config/shortlists.toml`; `issue` cleared | the build of the part closes |
| declined | `declined = [...]`; `issue` cleared | the forecast finds a crate not in `declined` |

### The forecast

From [How do tools and projects find the crates that could meet a stated need?](https://github.com/kalonji-tools/purba/issues/994#issuecomment-6891284107), [Can a script measure the levels of a crate that purba does not lock, as research/future-crates.md measured them by hand?](https://github.com/kalonji-tools/purba/issues/995#issuecomment-6891407459), [Where does the forecast write the shortlist, and what replaces the lines of the record that freeze it?](https://github.com/kalonji-tools/purba/issues/997#issuecomment-6892233365) and [Does lint:crates read .config/shortlists.toml, and how do it and the forecast share one formula?](https://github.com/kalonji-tools/purba/issues/1000#issuecomment-6892571486).

`mise run forecast` is written in bash and jq. It reads `.config/needs.toml` only.

1. **It picks the lines.** A line with no `issue` and no entry in `.config/shortlists.toml`. With `--part <part>`, only that part's lines.
2. **It finds crates.** For each word, it queries `GET /api/v1/crates?keyword=<word>&sort=recent-downloads&per_page=20`, at most one request per second, with a User-Agent that names purba and no person. It merges the crates of a line's words, and drops each crate in `declined`. It reports a word that finds no crate.
3. **It runs the checks**: known advisory, licence and source. It prints each result. The issue keeps or declines the crate.
4. **It measures the eight levels** with the rules of [the measure research](https://github.com/kalonji-tools/purba/blob/24e9e063f54b465c7dbfcbfce2cff5f914c547d1/research/crate-forecast-measure.md). A level that no script gives counts as 3, and `unmeasured` names it.
5. **It computes pain and `needs`** with `scripts/crate-pain.jq`.
6. **It prints the body of one issue for each line**: the need, its words, and each crate with its version, check results, levels, `unmeasured`, pain and `needs`. A line whose forecast finds no crate gets `declined = []`.

The cut-off of 20 per word: on the 15 crates that no mode of the research found, keywords picked in the words of crates found 11 in a top 3, 12 in a top 10, and 14 in a top 20 or a top 50. That count is an upper bound: the person who picked the words knew the crates.

| cost | for each crate |
|---|---|
| time | about 8.5 s |
| crates.io | 2 requests, at one per second |
| GitHub | about 3 requests, with a token |
| the build | runs the crate's build scripts and proc macros, so the forecast measures in a scratch directory |

A line with two words reads at most 40 crates, about 6 minutes.

### The issue

From [Where does the forecast write the shortlist, and what replaces the lines of the record that freeze it?](https://github.com/kalonji-tools/purba/issues/997#issuecomment-6892233365).

- An entity opens the issue from the forecast's output, and writes its link in `issue`.
- The issue vets: it judges trust, and keeps or declines each crate.
- When it concludes, it writes an entry in `.config/shortlists.toml` for each crate it kept, or names each crate in `declined`.
- An entity drafts trust and relief. The person who approves the pull request accepts them.
- The design of the part still scores relief and picks.

### The shortlists: `.config/shortlists.toml`

From [Where does the forecast write the shortlist, and what replaces the lines of the record that freeze it?](https://github.com/kalonji-tools/purba/issues/997#issuecomment-6892233365) and [Does lint:crates read .config/shortlists.toml, and how do it and the forecast share one formula?](https://github.com/kalonji-tools/purba/issues/1000#issuecomment-6892571486).

```toml
[read-flags.clap]
version = "4.6.7"
measured = "2026-11-14"
blast-area = 1
upkeep = 1
maintainers = 1
upstream-review = 3
tests = 1
unsafe = 1
api-churn = 1
owner-in-purba = 3
unmeasured = []
needs = 2
built = "<the issue that builds it>"
```

- Only a concluding issue writes the file.
- The entry has no `pain` and no link to the issue that discussed it.
- `needs` is the lowest relief that joins: `2` below pain 2, `3` below pain 3, and `"never"` at pain 3.00.
- The file starts from [the frozen shortlists](https://github.com/kalonji-tools/purba/issues/962#issuecomment-6876192563), with the levels of [`research/future-crates.md`](https://github.com/kalonji-tools/purba/blob/8607015ff23c21b1c41fea9d17c6f693502f6679/research/future-crates.md), measured on 2026-11-14. So the 12 lines start shortlisted, and the first forecast reads none of them.

### When the forecast runs

From [When does the forecast run?](https://github.com/kalonji-tools/purba/issues/998#issuecomment-6892340907) and [Does lint:crates read .config/shortlists.toml, and how do it and the forecast share one formula?](https://github.com/kalonji-tools/purba/issues/1000#issuecomment-6892571486).

| event | where it runs |
|---|---|
| a pull request adds a need line | in that pull request, before the line merges |
| a pull request changes a line's `words` | in that pull request. The reviewer checks that it ran |
| the design of a part starts | `mise run forecast --part <part>`, for the part's declined lines |
| a pull request changes a threshold of the levels table | in that pull request: it measures each entry of `.config/shortlists.toml` again, with the cut at the entry's `measured` date. The reviewer checks that it ran |

No workflow runs it, and nothing runs it on a schedule.

### The gates

| gate | refuses |
|---|---|
| `lint:needs` (new) | a line whose `part` is not in the order of design |
| | a line with no `words`, or no `stated` |
| | a line with no `issue`, no `declined`, and no entry in `.config/shortlists.toml` |
| `lint:crates` | an entry of `.config/shortlists.toml` with a level that is not 1, 2 or 3 |
| | an entry whose `needs` differs from what the formula gives from its levels |

`lint:needs` runs offline. It fetches no link and asks crates.io nothing.
The formula lives in `scripts/crate-pain.jq`, which `crate-verdict.sh` and the forecast both include.

### The records

- **A new record states the forecast:** the need register, the life of a line, the forecast, the issue and when the forecast runs. Its draft name is "a forecast finds the crates for each stated need".
- **[A crate joins when its relief exceeds its pain](https://github.com/kalonji-tools/purba/blob/af20414/docs/decisions/a-crate-joins-when-its-relief-exceeds-its-pain.md) keeps the formula and the shortlists.** Its lines change:

| line | after |
|---|---|
| [L121](https://github.com/kalonji-tools/purba/blob/af20414/docs/decisions/a-crate-joins-when-its-relief-exceeds-its-pain.md#L121)-[L129](https://github.com/kalonji-tools/purba/blob/af20414/docs/decisions/a-crate-joins-when-its-relief-exceeds-its-pain.md#L129) | the refusal list gains the two refusals of `lint:crates` above |
| [L142](https://github.com/kalonji-tools/purba/blob/af20414/docs/decisions/a-crate-joins-when-its-relief-exceeds-its-pain.md#L142) | links `.config/shortlists.toml` |
| [L145](https://github.com/kalonji-tools/purba/blob/af20414/docs/decisions/a-crate-joins-when-its-relief-exceeds-its-pain.md#L145)-[L146](https://github.com/kalonji-tools/purba/blob/af20414/docs/decisions/a-crate-joins-when-its-relief-exceeds-its-pain.md#L146) | `lint:crates` finds a moved verdict and a moved `needs`. A pull request that changes a threshold measures the shortlists again |
| [L148](https://github.com/kalonji-tools/purba/blob/af20414/docs/decisions/a-crate-joins-when-its-relief-exceeds-its-pain.md#L148) | gains: the design of a part runs the forecast for its declined lines when it starts |
| [L153](https://github.com/kalonji-tools/purba/blob/af20414/docs/decisions/a-crate-joins-when-its-relief-exceeds-its-pain.md#L153) | an issue that discusses a need writes its shortlist in `.config/shortlists.toml` when it concludes. Nothing else edits it |
| [L185](https://github.com/kalonji-tools/purba/blob/af20414/docs/decisions/a-crate-joins-when-its-relief-exceeds-its-pain.md#L185) | leaves. In its place: a threshold change relies on the pull request running the measure |
| Reach | gains `.config/shortlists.toml` and `scripts/crate-pain.jq` |

### What no script gives

From [Can a script measure the levels of a crate that purba does not lock, as research/future-crates.md measured them by hand?](https://github.com/kalonji-tools/purba/issues/995#issuecomment-6891407459).

- relief and trust: an entity drafts them, and the person who approves accepts them;
- blast area's "another part names the crate's types", because no part has a design;
- owner in purba's level 2;
- review and tests of a crate whose forge is not GitHub, or whose CI is not GitHub Actions;
- a level as it was on a past day. The cut at `measured` restores versions and commits, not a pull request that GitHub no longer serves.

### Considered options

Each closed issue of this map holds the options it weighed. This spec weighed two more:

| question | picked | lost | source of the lost option |
|---|---|---|---|
| the crates a query keeps for each word | the top 20 | the top 50 | the `kw` mode of [the sources research](https://github.com/kalonji-tools/purba/blob/732f6fb60a4443ae60a6dcd3e8d23fb160500553/research/crate-forecast-sources.md) |
| the home of the forecast's rules | a new record | [a crate joins when its relief exceeds its pain](https://github.com/kalonji-tools/purba/blob/af20414/docs/decisions/a-crate-joins-when-its-relief-exceeds-its-pain.md), which holds the shortlists today | the record on `af20414` |

### The build tasks

The map files them when this spec is agreed.

| task | builds | blocked by |
|---|---|---|
| ① the shortlists and the shared formula | `scripts/crate-pain.jq`; `crate-verdict.sh` includes it; `.config/shortlists.toml` and its seed; the two refusals of `lint:crates` and their `bats` tests; the lines of the crate record except L148 | — |
| ② the need register | `.config/needs.toml` and its 12 lines; its entry in `.config/readers`; `lint:needs` and its `bats` tests; the new record, without the forecast | ① |
| ③ the forecast | `mise run forecast` and `--part`; the query, the checks, the measure and the issue body; the measure of each entry with a cut; the forecast in the new record; L148 of the crate record | ①, ② |

Assisted-by: Claude:claude-opus-5-5
