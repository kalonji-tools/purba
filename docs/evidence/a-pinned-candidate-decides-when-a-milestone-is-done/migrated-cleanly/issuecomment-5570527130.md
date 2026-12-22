## Resolution

**The word is removed. It is not made precise, and it does not become a gate.**

### Why removal, not definition

oxitest built three gates on predicates that cannot decide, and all three failed the same way.

| gate | why it cannot decide | what it cost |
|---|---|---|
| `unused-fixture` | `FixturesProxy.__getattr__` resolves at run time; nothing records a proxy access statically | refused branches |
| `check_band_record.py` | a person-authored membership list, 630 lines plus a 334 KB record | found no defect; forced regeneration in 4 of 12 commits |
| coverage percent | one `assert True` moves the number | gated nothing |

`kalonji-tools/oxitest#2205` measured **seven of eleven** strict mechanisms defective and stated the rule that decides this ticket:

> A detector that is good enough to **suggest** is not thereby good enough to **gate**. A false positive costs a suggestion nothing. It costs a gate a refused branch.

"Migrated cleanly" is a fourth candidate for the identical mistake. [Distinguish a milestone from a feature](https://github.com/kalonji-tools/purba/issues/16) had already routed around it without saying so: the human accepts the desired-state suite at **task two**, and the end state is mechanically green or not green. There is no third moment at which a person reads a finished diff and gives a verdict, so the word had no job left to be made precise for.

### Reviewability is decisions, not size

⚠️ **My framing that PR size is the problem was wrong.** A signature change across 500 files is contained — one decision, propagated mechanically. A 55-line change doing several things across scopes is not. The cost is the number of independent decisions the reader must hold.

Marks partition the desired-state suite along that axis: tests carrying no mark carry no decision and are verified by the coverage check rather than read; a marked test carries exactly one decision, and its reason is beside it. The page a person reads at task two is then generated, and its length is the number of decisions, not the number of lines.

### No new exclusion vocabulary

The four labels this ticket set out to name already exist as marks.

| proposed label | already is |
|---|---|
| `known-failure` | `@mark.xfail(reason=…, raises=…)` |
| `no-plugin` | `@mark.skip(reason=…)` |
| `invalid-under-model` | `@mark.skip(reason=…)` |
| `broken-upstream` | decided by the vanilla-pytest control leg; needs no mark |

`xfail` is `strict=True` by default and turns a pass into `XPassedResult(strict=True)` (`python/oxitest/_bridge/_mark_registry.py:110,125`), so **an exclusion that stops being true fails the build**. That is the anti-rot property `check_band_record.py` never had — and which oxitest built by hand for its one underivable list, whose comment reads *"An entry that stops answering a live refusal fails the gate, so this list can only shrink without a deliberate edit."* Marks give it for free.

**Rule: every mark must have a mechanical reader** — one that changes the result (`skip`, `xfail`) or one that selects (`-E 'mark(...)'`). A mark only a person reads is the band record again: an annotation with nothing to report the day it goes stale.

⚠️ **oxitest has no inert mark, and I claimed it did.** I named `slow` and `docs` as read by nobody. They are selector-read: the query DSL carries `mark()` as a predicate, documented on the flag itself — `/// Filter tests using the query DSL expression (e.g. "name(foo) & mark(slow)")`, `src/config/cli/shared.rs:7`. There is no counter-example in the prototype.

### The three states of an upstream test

A coverage mark on each migrated test records which upstream test it covers, surviving the rename that migration performs. Two sets, neither authored as a list:

| set | produced by |
|---|---|
| **U** | the control leg — vanilla pytest collects the pinned upstream |
| **F** | purba collects the fork; every coverage-mark argument |
| **U − F** | upstream tests nobody named — **holes**, computed, reported |
| **F − U** | a nodeid absent at the pin — a typo or a moved pin. Hard error |

So every upstream test is **migrated** (a real fork test names it), **excluded** (a stub names it and carries `skip`/`xfail` plus a reason), or a **hole** (nobody named it; computed, never authored). The complement stays computed, as [Distinguish a milestone from a feature](https://github.com/kalonji-tools/purba/issues/16) required, while a deliberate exclusion's reason sits in the tree where `xfail(strict=True)` can clear it.

⚠️ **Amendment to that ticket's word.** It says *bijection*, which is strictly one-to-one and forbids splitting one upstream test into two clearer ones or merging two into one — both of which are **expression**, which the same ticket makes free. The invariant relaxes to **total coverage**: a fork test may carry several coverage marks, several fork tests may name one upstream test, and every upstream test must be named, stubbed, or reported as a hole. The protection it was written for — you cannot quietly drop the hard tests — is unchanged.

### What the pinned fork may change

"Test and support files only" was under-specified; it left no room for the files that make the fork runnable at all.

| category | rule |
|---|---|
| **product source** — the library under test | **frozen at the pin** |
| **test and support files** | free |
| **build and run configuration** — dependency declaration, runner config, CI invocation | changed only as far as needed to install and invoke purba |

The first row is the one rule here that **can** be a gate: `git diff <pin>..fork -- <source paths>` is empty or it is not. Decidable, no detector, no judgement — which is why it survives the rule that removed "cleanly". A migration that needs a source change has found a wrong candidate or a wrong purba; both are findings, neither is a migration.

### One fork per candidate

The fork is **per candidate, shared across milestones**, not per milestone — otherwise `kalonji-tools` accumulates one repository per milestone, and two forks of one candidate drift with nothing comparing them. Large candidates are expected to carry several milestones over time; the count of candidates is likely one to three and belongs to [Decide the distilled feature set](https://github.com/kalonji-tools/purba/issues/10).

Each test carries an **owning mark** naming its milestone. It has two mechanical readers: the coverage check, which uses it to stop a later milestone re-claiming a test an earlier one migrated, and `-E 'mark(<milestone>)'`, which lets a developer iterate on one milestone's slice without running every test already migrated. That second reader is the concrete argument for the shared fork.

### Evidence retired during this ticket

⚠️ **The loguru migration is retired, and its four support files with it.** I built a four-class taxonomy of support code on them; v4 removes the ground from under it. `patch_context()` is a hand-rolled monkeypatch that `Patcher` now supplies (`python/oxitest/__init__.py:145`). `_naming.py` works around an opaque module `__name__` that `7bf2f70b fix: give test modules a real dotted identity (#1680)` fixed. `_utils.py` and the abandoned `tests/typesafety/` describe oxitest's architecture and plugin surface, neither of which purba has chosen.

⚠️ **Three figures in this ticket's own body do not hold.** Measured against the tree: `tests/typesafety/` is one YAML file with **32** `- case:` entries, not 47 tests, and the migration left it untouched; `tests/conftest.py` is **371** lines upstream and **415** on the branch, a +44 delta rather than a 423-line rewrite; the diff is **+7,916 / −3,910 across 62 files**, not +7,362 / −3,916 across 60.

⚠️ **`Yasu-umi/pytest-rs` is not used here.** It was found the day before this ticket was worked. purba follows oxitest's learnings, and a project discovered yesterday is not one of them.

### Deliberately not decided here

- **The coverage mark itself** — its design, purpose, name, and how it behaves under the strictness dial. It is a product feature with value beyond purba's own development, and a mark without teeth loses its place. → its own ticket.
- **The milestone shapes.** A milestone may be **additive** (new tests), **replacing** (a rewrite at constant coverage, reviewed as a diff), or **performance** (a pre and post measurement, where possibly no test changes at all). ⚠️ **Green does not serve the third** — the same break [Distinguish a milestone from a feature](https://github.com/kalonji-tools/purba/issues/16) found when the failure report could not be rendered by any clean migration. oxitest has already run this failure: `kalonji-tools/oxitest#2166` closed under the title *"The benchmark workflow measures nothing — a stale corpus, an unfinished dogfood arm, and a silent baseline"*, with its comparison arms still open at `#2178`. → its own ticket.
- **The run matrix** — isolation and whole, purba and the control leg. They are two signals, not two options: whole catches one milestone breaking another's migrated tests; isolation establishes a test is green alone, so a failure only in the whole run localises to interaction. → [Design the candidate-runner harness](https://github.com/kalonji-tools/purba/issues/17), which already owns matrix shape.
