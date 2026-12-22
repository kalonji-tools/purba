## Resolution

### ⚠️ Two corrections to this ticket's inputs

**1. The subsystem sizes in [#4](https://github.com/kalonji-tools/purba/issues/4) are raw line counts, and `src/` is 56% inline test code.** #4 called `src/inspect/` *"the largest directory in `src/`"* at 11,639 lines — **in production terms it is 3,863, and `pipeline` at 5,312 is the largest.** ⚠️ **Parallel execution — a headline feature — is 318 production lines.** `__all__` holds **45** entries.

**2. "Third-party use" was removed as an axis mid-ticket.** ⚠️ **Every "zero third-party use" reading was the same fact restated — oxitest had no users.** It looked like three independent condemnations of `inspect`, `doctest` and `query`; it was one constant triple-counted. It was also structurally biased: the only consumer was a *plugin*, so the plugin surface scored while everything an end user touches scored zero by construction.

## The skeleton — eight items

⚠️ **The admitting rule is not "high demand". It is: does it constrain the fixture model, which is already skeleton and cannot be bolted onto afterwards?**

| in the skeleton | why |
|---|---|
| **collection** | every candidate needs it; no candidate *asks* for it |
| **execution** | as above |
| **the fixture model** | the strongest demand signal in the ecosystem — **104 open pytest issues, 19.8% of pytest's changelog since 8.0** — and the one subsystem oxitest built entirely in Python (4,441 lines, zero Rust) |
| **the assert rewriter** | ⚠️ moderate signal **because it works** — its demand evidence is the unittest migration, not the tracker. Keep it; do not expect to improve it |
| **the Rust/Python seam** | [#6](https://github.com/kalonji-tools/purba/issues/6)'s subject |
| **outcome reporting** | the minimum that makes a failure legible — **not** the reporter subsystem |
| ⚠️ **parallel execution** | **NEW to the skeleton.** xdist's top three issues are *fixture scope colliding with a process boundary*; oxitest already had to make `lifetime="session"` **raise** |
| ⚠️ **async support** | **NEW to the skeleton.** pytest-asyncio **removed its `event_loop` fixture in 1.0.0** precisely because modelling the loop as a fixture forced it into pytest's scope system |

⚠️ **Parallel and async entered on entanglement, not popularity** — though both also carry strong demand (15.2% and 27.6% of pytest installs). **Note the cost: parallel is 318 production lines serving the second-strongest demand in the ecosystem. The skeleton is where purba builds, not ports.**

## The query language — a standalone feature, justified by necessity

⚠️ **Reclassified after the human's argument, and my original position was methodologically inconsistent: I condemned the query compiler on "11 reactions" immediately after relaying the research's own finding that reactions are anti-correlated with severity.**

Three things carry the reclassification:

- ⚠️ **IDE demand is structurally invisible to the method used.** PyCharm, the VS Code Python extension and every test explorer shell out to `pytest --collect-only -q` and parse text. **They never file issues on pytest. The heaviest users of selection are absent from the corpus by construction.**
- ⚠️ **A fragmented feature scatters its own complaints.** pytest's selection surface is `-k`, `-m`, `--deselect`, `--ignore`, `--ignore-glob`, node IDs, `--lf`, `--ff`, `--nf`, `-x`, `--maxfail`, `--collect-only`. A complaint about `--ignore` files under `topic: collection` (74 issues), one about `-k` under `topic: selection` (11). **The label undercounts because the thing is fragmented — which is the defect.**
- ⚠️ **[#16](https://github.com/kalonji-tools/purba/issues/16) already settled that no candidate can ever justify it** — *"a candidate exercises the test-authoring surface and never the operator surface."* So "awaits a candidate" is not a holding position for it; it is a permanent no. **#16's standalone-feature carve-out, defined by necessity, is its home** — selecting a subset of tests is necessary *as a command*.

⚠️ **And it is not ergonomics on top of the framework — it is the operator-side expression of the seam's only real advantage.** `src/prescan.rs`: *"Scans Python files **without importing them** … **filtering before import**."* Filtering from a static AST is what makes a large suite selectable in milliseconds rather than 197 seconds, and **it is the thing pytest structurally cannot do**, because its selection happens after its collection and its collection *is* import. The query language and static prescan are one design.

**The current implementation is not carried forward.** ⚠️ `--fzf` calls an undeclared external binary and has **0 tests**.

## No plugin API

The 2,149 `pytest-*` packages looked like the strongest evidence on the board. ⚠️ **But the two plugins that dominate it are `xdist` (15.2%) and `asyncio` (27.6%), and both are plugins only because pytest's core refuses to grow** — nicoddemus: *"About any kind of external extension to pytest, in any language, is at principle a **no-go for the pytest core**."* **The plugin ecosystem is a pressure valve, not a demand signal**, and the skeleton above just put both in core.

⚠️ **Honest remaining gap: 2,149 packages is a long tail, and some of it is genuine third-party integration (Django, Flask, Hypothesis). That is the shape of a future candidate — and this ticket's body demands a *named* third-party project that would prove the API. None was found, so the answer is no.** ⚠️ **The earlier argument from "oxitest's plugin API has one frozen consumer using 7 of 45 names" is withdrawn as circular — a plugin naturally uses the plugin surface.**

## No starting surface

[#16](https://github.com/kalonji-tools/purba/issues/16) **refused** an up-front scope written as paths and nodeids and made membership the computed complement; deciding a surface here re-imports what was thrown out. ⚠️ **purba's starting public surface is empty until a candidate is pinned.** This ticket owns the **items**; [#24](https://github.com/kalonji-tools/purba/issues/24) owns the **categories**.

## Refused, with the evidence

| feature | why |
|---|---|
| **the `inspect` TUI** | ⚠️ **zero mentions across 682 open, 5,703 closed and 930 discussions.** Not a weak signal — an absent one. **3,863 production lines.** |
| **the doctest engine** | 0.11% of the user base, and ⚠️ **cargo-nextest refused doctests outright as *"quite far outside nextest's remit as a test runner"*.** oxitest went *beyond* pytest with a coverage ratchet **no complaint anywhere asks for.** |
| **JUnit / machine-readable output** | a 2017 issue at 12 reactions; nextest classes it incidental and its own JSON is still experimental. ⚠️ **[#24](https://github.com/kalonji-tools/purba/issues/24) put machine-readable output in the public API *categories* — a category may be empty until something fills it. Ship the minimum a CI system consumes; design nothing.** |
| **strict mode** | ⚠️ **neutralised — pytest shipped `strict` in 9.0 on 2025-11-05.** Validated as a need, dead as a differentiator; and `oxitest#2205` found **7 of 11** of oxitest's own strict mechanisms defective. |

## ⚠️ Handed to [#6](https://github.com/kalonji-tools/purba/issues/6): a falsifier, and a benchmark that must run before the seam is designed

pytest #12813 — **197.54 s to collect 35k tests** — was closed `not_planned` **by a maintainer arguing a Rust rewrite would not help**: *"the actual collection (importing files) will still need to be done by the Python interpreter; together with that we have the entire fixture system which still needs to live on the Python side."* A Rust collector plugin then shipped, **produced a different number of collected tests, and died in three days.**

⚠️ **But that argument assumes an architecture oxitest already left: `prescan.rs` parses rather than imports.** So the benchmark's hypothesis is **not** *"is Rust faster at pytest's architecture"* — it probably is not, and that is the wrong question. It is: **can static prescan plus a query answer a filtered selection over an import-bound corpus without paying the import cost?** That is falsifiable, it is about the redesign rather than the language, and ⚠️ **running it after the architecture is designed is worthless.**

**The governance half of the seam argument survives regardless** and is independently confirmed twice — nicoddemus above, and nextest: *"cargo test cannot just change how it works without breaking backwards compatibility, while nextest did not have this constraint."* ⚠️ **A successor argument rests on the incumbent being CONSTRAINED, never on it being bad.**

## Spun out

[Should purba parse Python with ruff's parser rather than `rustpython-parser`?](https://github.com/kalonji-tools/purba/issues/26) — the parser turned out to be load-bearing rather than incidental, since static prescan sits on it. ⚠️ **`rustpython-parser`'s crate is `0.4.0`, last published 2024-08-06 — over two years — while `RustPython/Parser` had a commit on 2026-09-01. Repo activity says maintained; the release date says otherwise. `ruff_python_parser` is at 0.0.12, published 2026-09-03.**
