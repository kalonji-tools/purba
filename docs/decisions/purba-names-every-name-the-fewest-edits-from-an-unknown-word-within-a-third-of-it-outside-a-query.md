# purba names every name the fewest edits from an unknown word, within a third of it outside a query

## Context and Problem Statement

When a tester writes a word that purba does not know, fourteen sites name the name nearest to it.
Before this record, three sites measured a ratio of shared letters, nine counted edits, and two checks of a fixed word allowed one edit.
Eight of the nine sites of edits named a nearest at any distance.
On a tie, each site named one name.

| fact | source |
|---|---|
| a key of a `use(…)` as near `user2`, `user3` and `user1` named `user3` | [probe-main.txt L6 at c8f7d91e](../evidence/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query/nearest-name-blind-rating/probe-main.txt) |
| on that tie, with 5 as best: each tied name 5.00, no name 4.67, and first as read, sorts first and sorts last 2.67 each; pytest 2.33, oxitest 3.67 | [README.md L44-L52 at c8f7d91e](../evidence/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query/nearest-name-blind-rating/README.md#the-scores) |
| on seeds 0, 2, 3 and 4, with 5 as best: rustc's edits 5, 5, 4 and 5; clang's edits 5, 5, 1 and 3.33; the ratio 1, 1, 3 and 4; CPython's weighted edits 1, 1, 1 and 2.33 | [README.md L54-L61 at c8f7d91e](../evidence/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query/nearest-name-blind-rating/README.md#the-scores) |
| the ratio and CPython's weighted edits refuse loguru's own `reset_logger` on every run | [README.md L30, L32, L35 at c8f7d91e](../evidence/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query/nearest-name-blind-rating/README.md#the-versions) |
| each of the four metrics refuses the helper `latest_value`, and the code before this record does not; each, and that code, refuses `best_guess` | [probe-helpers.txt L4-L39 at c8f7d91e](../evidence/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query/nearest-name-blind-rating/probe-helpers.txt) |
| of ten finders, seven refuse `def toast_bread()`, and only rustc's leaves it and still catches `tset` | [issuecomment-7972463315.md L10](../evidence/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query/nearest-name-research/issuecomment-7972463315.md) |
| rustc counts the edits character by character, and a swap of two neighbours is one edit | [`edit_distance.rs` L24-L100 at 1.100.1](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_span/src/edit_distance.rs#L24-L100) |
| rustc first takes a name that differs only in case, then a name within ⌊max(n, 3) / 3⌋ edits, where n counts the characters of the word | [`edit_distance.rs` L212-L224 at 1.100.1](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_span/src/edit_distance.rs#L212-L224) |
| with one cutoff at the fourteen sites, 29 tests flip, and at a term of a query 9 of them lose a good name | [issuecomment-7985313409.md L13, L37](../evidence/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query/nearest-name-probes/issuecomment-7985313409.md) |
| no function of the tests of click at `328622d2` or of loguru at `03de3240` is near `test`, under the code before this record or under rustc's cutoff | [issuecomment-7986213980.md L205-L216](../evidence/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query/nearest-name-probes/issuecomment-7986213980.md) |

## Considered Options

- **One name on a tie: the first as read, the first sorted, or the last sorted.** Each scored 2.67, and picks one of three names that are as near.
- **No name on a tie, and each parameter listed.** It scored 4.67, and it does not mark the near names.
- **The ratio of `difflib`.** It refuses loguru's `reset_logger` on every run.
- **CPython's weighted edits.** It refuses `reset_logger`, and runs on past `tset_bread`.
- **clang's edits, with no swap.** It runs on past `tset_bread`, and names no tag for `slwo`.
- **A cutoff of a third of the shorter of the two words.** It leaves `latest_value`, but no rater saw it.
- **One edit at the two checks of a fixed word.** The finder then keeps a second cutoff.
- **The cutoff at a term of a query too.** Nine tests lose a good name, on lines that no rater saw.
- **A cutoff on the part of a path that differs.** It is a new measure, and no rater saw it.
- **The finder at the three sites of a ratio alone, or outside the two checks of a fixed word.** Each other site keeps a finder of its own.
- **One wording at each site.** Each line already has the words of its record.
- **The finder in configuration.** The line of configuration then names fixtures and query too.
- **The finder in errors, and a copy in configuration.** Two copies of one metric can drift apart.

## Decision Outcome

**Reach:** `crates/errors/src/near.rs` `crates/errors/src/lib.rs` `crates/config/src/lib.rs` `crates/fixtures/src/lib.rs` `crates/selection/src/near.rs` `crates/selection/src/pattern.rs` `crates/selection/src/purba_comment.rs` `crates/selection/src/aliases.rs` `crates/selection/src/platform.rs` `crates/selection/src/term.rs` `crates/selection/src/unnamed.rs` `crates/selection/src/reach.rs` `crates/selection/src/with_cases.rs` `crates/selection/src/tag.rs` `crates/query/src/alias.rs` `scripts/check-wiring.sh` `crates/errors/tests/near.rs` `crates/query/tests/alias.rs`

**Area:** configuration, errors, fixtures, query, selection

**One finder in `purba-errors` names the nearest name at each site. It counts rustc's edits and names each tied name. Outside a query, a name is near within a third of the word. A term of a query names its nearest at any distance.**
rustc's edits scored best on each seed, and each tied name scored best on the tie.
rustc's cutoff is the only one of ten that leaves `toast_bread` and catches `tset_bread`.

- **The metric is rustc's edits.** An edit changes, adds or drops one character, or swaps two neighbours. Case counts. purba takes it from [rustc's `edit_distance`, L24-L100](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_span/src/edit_distance.rs#L24-L100). rustc first tries a match that ignores case, [at L216](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_span/src/edit_distance.rs#L216). purba does not, so `Test` is one edit from `test`.
- **Outside a query, a name is near within ⌊max(n, 3) / 3⌋ edits, where n is the number of characters of the word.** rustc counts n so [at L220-L224](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_span/src/edit_distance.rs#L220-L224), and a `:` or a `_` counts. The tester wrote the word: a key of a case or of a `use(…)`, a tag, a variable, or a folder of `pythonpath`. It is also a key under `[tool.purba]`, a system, an item of `test-files`, the first word of a function, or the prefix of a comment. At a stock that lacks a method, the word is that method, and the names are the functions of its class. The two checks of a fixed word read the word in lower case.
- **A term of a query names its nearest at any distance.** The four sites are an alias, an id, part by part, a name and a path. The line names an alias as near as an id, and not the id, as [purba picks a test by its name](purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md#decision-outcome) decides.
- **A tie names each tied name, in the order that the site gives.** The names join as `a`, `a or b`, or `a, b or c`. A name that the site gives twice is one name. rustc names the first of a list that it sorts. purba names each, because one name of three that are as near scored 2.67.
- **Each line keeps its own words.** Where no name is near, a line says what it says when it finds none. The line of `test-files` then ends after `which is none of …`, as the line of a key under `[tool.purba]` does.
- **The crate of configuration uses `purba-errors`.** A concern's crate may use the crate of another concern. It may use no part.

| what the tester writes | before | after |
|---|---|---|
| `use(db, user4="d")`, where `db` takes `user2, user3, user1` | `did you mean user3?` | `did you mean user2, user3 or user1?` |
| `def latest_value(x)` in a test file | runs | `[name-near] latest_value is not a test, and its name is near the prefix test` |
| `# purba: tag[a.b]` | `did you mean "slow"?` | `holds no tag "a.b"` |
| `# porbo: tag[slow]` | the test runs, and no line says why | `line 41 starts # porbo:; did you mean # purba: tag[slow]?` |
| `PURBA_WORK`, three edits from `PURBA_WORKERS` | ignored | `PURBA_WORK is no variable of purba; the nearest is PURBA_WORKERS` |
| `plates` under `[tool.purba]` | `the nearest is platform` | no name |
| the key `m`, where the test takes `n` | `test_unknown_key takes n` | `did you mean n?` |
| `path(tests/*_x.py)`, beside `tests/test_a.py` and `tests/test_b.py` | `the nearest is tests/test_a.py` | `the nearest is tests/test_a.py or tests/test_b.py` |

**Downside:**

- **Selection refuses a helper whose first word has six characters and is two edits from `test`, such as `latest_value`.** The tester renames it.
- **Two cutoffs: a third of the word outside a query, and none at a term of a query.** A far term of a query still names a poor guess, such as `fast` for `tests`.
- **The cutoff grows with the word.** `PURBA_IMPLICIT_ROOT` is near a variable within six edits, where two held before.
- **A far word gets no name at a site that named one before.** `plates` loses `platform`.
- **A key of one letter names an input of one letter.** `m` gets `did you mean n?`.
- **Query joins the tied aliases in a copy of the words of `either`.** Query takes the finder from selection, so that a test of the grammar builds no crate of errors.

## Confirmation

`mise run test:rust` checks the edits, the cutoff, a tie and the words of `either` in `crates/errors/tests/near.rs`.
It checks a tie at the variable, the key under `[tool.purba]`, the tag and the item of `test-files`.
It also checks a tie at an alias, an id, a name and a path.
It checks a word past the cutoff at those four sites and at the system.
It also checks one at the first word of a function and at the prefix of a comment.

On the wheel, `mise run test:wheel` checks a tie and a word past the cutoff at three sites.
They are the key of a case, the key of a `use(…)` and the method of a stock.
`mise run lint:wiring` refuses a concern's crate that uses a part.

The site of a folder of `pythonpath`, which [a folder of pythonpath that does not exist is a project error](a-folder-of-pythonpath-that-does-not-exist-is-a-project-error.md#decision-outcome) adds, does not exist yet.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) gives the dial `pythonpath` to assertion.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds that site.

[Which rule finds the name nearest to a word that purba does not know, when two names are as near?](https://github.com/kalonji-tools/purba/issues/1685) decided this record.
[How do compilers, command-line tools and test runners find the name nearest to an unknown word, and how do they break a tie?](https://github.com/kalonji-tools/purba/issues/1731) found the ten finders.
[How do raters who know nothing of the design score the name that purba gives for a word it does not know: five rules on a tie, and four metrics?](https://github.com/kalonji-tools/purba/issues/1732) rated the five rules and the four metrics.

## Evidence

- **[nearest-name-blind-rating](../evidence/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query/nearest-name-blind-rating/).** The README, the prompt, the key, the scores of each rater and three probes of a blind rating. It rated five rules on a tie and four metrics. They come from the branch `proto/1732-nearest-name` at `c8f7d91e`. Three raters, each in a fresh context, seeded each fault alone and scored the report of each version. Each version is a wheel of purba built from that branch.
- **[nearest-name-research](../evidence/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query/nearest-name-research/).** The findings and the resolution of [How do compilers, command-line tools and test runners find the name nearest to an unknown word, and how do they break a tie?](https://github.com/kalonji-tools/purba/issues/1731), as they read on 2026-12-22. An agent wrote both. It read the source of each tool at a named tag, and ran each tool it could.
- **[nearest-name-probes](../evidence/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query/nearest-name-probes/).** The probe of the tests that one cutoff flips, on [Which rule finds the name nearest to a word that purba does not know, when two names are as near?](https://github.com/kalonji-tools/purba/issues/1685), and the first probe of [feat: name each tied name, and a near name by rustc's edits](https://github.com/kalonji-tools/purba/pull/1736). Both are as they read on 2026-12-23. An agent wrote both. Each runs a wheel built from a named commit.
