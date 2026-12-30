# purba picks a test by its name, and the tests of a run by one query

## Context and Problem Statement

[Selection](../../LANDSCAPE.md#the-parts-and-their-dependencies) was first in [the order of design](https://github.com/kalonji-tools/purba/blob/3093871b/LANDSCAPE.md?plain=1#L177).
A run took one path to one `.py` file.
The choice of a query waited for this design.
[A test carries only purba's own decorators](https://github.com/kalonji-tools/purba/blob/3093871b/docs/decisions/a-test-carries-only-purbas-own-decorators.md?plain=1#L74) left to it how a run picks its files by platform.

| fact | source |
|---|---|
| a run takes exactly one path to one `.py` file, and no flag; a directory and a query lost to the design of selection | [the record of a tester's run, L23 and L41](https://github.com/kalonji-tools/purba/blob/3093871b/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md?plain=1#L23-L41) |
| parsing keeps each function of the file whose name starts with `test` | [`crates/parsing/src/facts.rs` L294](https://github.com/kalonji-tools/purba/blob/3093871b/crates/parsing/src/facts.rs#L294) |
| in 9 pinned suites, a folder marker alone misses 17 of 189 test files, and catches 141 other files | [selection-test-markers.md L14 at 93af24df](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/test-marker-survey/selection-test-markers.md#summary) |
| over 18 repositories, `*_test.py` names 2 files, and neither holds a test that purba can run; `tests.py` names 225, and 223 hold only methods of a class | [issuecomment-7160743608.md L3](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/test-file-layouts-research/issuecomment-7160743608.md), counted from [files.tsv.gz at e94f4626](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/python-test-file-layouts/files.tsv.gz) |
| when every public function of a test file is a test, the misspelled `tset_checkout` runs and passes, and purba refuses 956 helpers that it cannot call | [RESULTS.md L63-L103 at 41daeb4e](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/marking-strategy-runs/RESULTS.md#what-each-strategy-did-in-the-probe) |
| a check for a name one edit from `test` finds no function in the 189 test files | [RESULTS.md L97 at 41daeb4e](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/marking-strategy-runs/RESULTS.md#each-near-miss-hit-judged) |
| nextest 0.9.25 deprecated `--platform-filter` for `-E 'platform(...)'`; its reference says that "developers can learn the query language once and use it everywhere" | [nextest's changelog L2067-L2068](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.149/site/src/changelog.md#L2067-L2068), [filtersets L19-L23](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.149/site/src/docs/filtersets/reference.md#L19-L23) |
| Jujutsu and Mercurial save a query as an alias that takes an argument | [Jujutsu's `revsets.md` L596-L602](https://github.com/jj-vcs/jj/blob/v0.47.1/docs/revsets.md#L596-L602), [Mercurial's `revisions.txt`](https://foss.heptapod.net/mercurial/mercurial-devel/-/blob/7.1.2/mercurial/helptext/revisions.txt), L162 to L165 |
| nextest and pytest rerun the failures of a run from a record that they wrote | [nextest's `rerun.md` L9-L13](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.149/site/src/docs/features/record-replay-rerun/rerun.md#L9-L13), [pytest's `cache.rst` L13-L18](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/how-to/cache.rst#L13-L18) |
| each query language drew fixes to its parser; pytest fails at 500 levels of parentheses, and Go's parser of `//go:build` lines drew CVE-2024-34158 | [selection-queries.md L16 at e362ebed](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/selection-query-survey/selection-queries.md#summary) |
| no probed language takes the id `store::migrate`, and a grammar written for purba parses it unchanged in each of five parser crates | [selection-languages.md L9 at bbb57b1c](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/query-language-survey/selection-languages.md#summary) |
| oxitest's `-E` gives `&` and `\|` the same rank | [selection-queries.md L15 at e362ebed](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/selection-query-survey/selection-queries.md#summary) |
| oxitest reads `tag(db) \| tag(slow) & !tag(db)` as 4 tests where purba's grammar reads 7; it picks a misspelled test by a part of its name, and exits 0 on an empty pick | [RESULTS.md L7-L43 at e61910fc](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/query-parser-comparison/RESULTS.md) |
| pest and chumsky pick the same tests in every row with the depth limit on | [RESULTS.md L6 at e61910fc](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/query-parser-comparison/RESULTS.md) |
| with the limit off, on a debug build, the shallowest failure measured is 3000 levels of `(` on pest | [RESULTS.md L152 at e61910fc](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/query-parser-comparison/RESULTS.md#the-depth-limit-255) |
| the shell refuses a query of 10000 ids, about 390 KB: "Argument list too long" | [RESULTS.md L74 at e61910fc](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/query-parser-comparison/RESULTS.md#the-grid) |
| in one blind round, which compares only with itself, with 5 as best: a tag scores 3.67 beside pytest's 3.67 and oxitest's 2.33; the line for a name near `test` scores 4.67 beside oxitest's 4.00 and pytest's 1.00; the failures printed as one query score 3.00 beside pytest's 4.00 and oxitest's 5.00 | [README.md L14-L16 at 6266c8a1](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/selection-forms-rating/README.md#the-three-forms) |
| raters scored against the line for a name near `test` that the run still exits 0; against the printed query, they scored its 105 to 120 characters to copy and quote, that purba keeps nothing, and that the shell refused it without quotes | [README.md L21-L22 at 6266c8a1](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/selection-forms-rating/README.md#the-three-forms) |
| an id holds only letters, digits, `_`, `-`, `.`, `/`, `:`, `[` and `]`, and stage one took any `.py` file whose name starts with `test_`; so a failure in `test_a b.py` made the rerun of `.purba/failed.q` refuse every failure | [query `lib.rs` L192-L195](https://github.com/kalonji-tools/purba/blob/a76e5924/crates/query/src/lib.rs#L192-L195), [`pattern.rs` L42-L46](https://github.com/kalonji-tools/purba/blob/a76e5924/crates/selection/src/pattern.rs#L42-L46), [issue-1308.md L16-L46](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/space-in-path-task/issue-1308.md) |
| an id ends its path at its first `::`, so a failure in `test_a::b.py` did the same | [selection `query.rs` L417-L421](https://github.com/kalonji-tools/purba/blob/a76e5924/crates/selection/src/query.rs#L417-L421), [issuecomment-7273175685.md L7, L9-L28](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/space-in-path-task/issuecomment-7273175685.md) |
| in one blind round, which compares only with itself, with 5 as best: the line that refuses such a file scores 2.00, 3.00 and 3.00 in three forms, beside pytest's 5.00 and oxitest's 4.00; two of three raters rank the form with a tag above the form without a tag | [README.md L16-L29 at c1cd06fc](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/unnamable-path-line-rating/README.md#the-form) |
| after `test`, Python takes 1,122 to 1,140 characters in a name, by version, that an id could not hold; nearly all are combining marks, such as the virama of `test_नमस्ते` | [test-id-characters.md L70-L85 at e52f9ca9](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/test-id-character-survey/test-id-characters.md) |
| a failure of `def test_a·b():`, or a blocked test in the class `TestA·B`, made the rerun of `.purba/failed.q` refuse every failure | [issue-1323.md L16-L45](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/unnamable-character-task/issue-1323.md), [test-id-characters.md L112-L131 at e52f9ca9](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/test-id-character-survey/test-id-characters.md) |
| none of five other runners writes its record of failures as input that the tester types, and none quotes an id in its own grammar | [test-id-characters.md L18-L20 at e52f9ca9](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/test-id-character-survey/test-id-characters.md#answer) |
| ruff's parser takes the characters of a name through `unicode-ident`, and binds the name in NFKC | [test-id-characters.md L53-L57 at e52f9ca9](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/test-id-character-survey/test-id-characters.md) |
| Python refuses each operator of a query and white space in a name; `unicode-ident` 1.0.24 takes `·` and the virama, and refuses each operator of a query | [issuecomment-7277543944.md L1, L6, L17, L20](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/typeable-id-decision/issuecomment-7277543944.md) |
| with `is_word` widened by `unicode-ident`, the rerun of `.purba/failed.q` ran `test_a·b` and `test_नमस्ते` beside another failure, and printed the refusal of `TestA·B::test_x` | [issuecomment-7279029085.md L94-L104, L109, L121-L131, L188](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/unicode-name-probes/issuecomment-7279029085.md) |
| with `unicode-ident`, `cargo tree -e normal,dev` names 2 crates from outside purba for `purba-query` and 82 for `purba-selection`; `toml` brings `winnow` into `Cargo.lock`, and ruff's parser brings `unicode-ident` | [issuecomment-7279061350.md L1, L44, L59-L80](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/unnamable-character-task/issuecomment-7279061350.md) |
| in one blind round, which compares only with itself, with 5 as best: on the five tasks of a tag, each rater's sum put a tag on the decorator above a tag in a comment, 20 · 20 · 20 against 19 · 18 · 17, and a misspelled `# purba:` prefix dropped the tag in silence | [README.md L14-L27 at f3c6769a](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/tag-forms-rating/README.md#the-tag) |
| in one blind round, which compares only with itself, with 5 as best: the line of a registered tag that no test carries scores 4.67 in both of its wordings, beside pytest's 2.00 and oxitest's 1.33 | [README.md L15 at 67d800ca](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/tag-fault-lines-rating/README.md#the-two-lines) |
| in one blind round, which compares only with itself, with 5 as best: after a run with one failed case, and one that passed with an error under its line, `rerun 1 failed, 1 project error` scores 5.00, `rerun 1 failed, 1 passed with a project error` 4.00, and `rerun 1 failed` 2.67, beside pytest's 3.33 and oxitest's 2.00 | [means.txt L2-L6 at e33e3eb4](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/rerun-line-rating/means.txt#L2-L6) |
| on a wheel of `b8b7ecc9`, after a run with those two cases, the tester fixed the failed case. The command of the line `rerun 1 failed` then exited 0, and the whole run still exited 4 | [issuecomment-8219753423.md L14](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/rerun-line-rating/issuecomment-8219753423.md) |
| in the same round, after a run that also has a test file that does not parse, the line with `1 project error` scores 2.67 and the line without it 4.00, because the query of neither held that file; no rater saw a query that holds it | [means.txt L12-L13 at e33e3eb4](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/rerun-line-rating/means.txt#L12-L13), [issuecomment-8219753423.md L32, L37](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/rerun-line-rating/issuecomment-8219753423.md) |
| in the same round, on a command whose failures a later run has replaced, a refusal that names two ways to continue scores 4.67, one that names no way 3.00, one that names one way 2.67, and a run of the later failures under the older seed 1.00, beside pytest's 2.67 and oxitest's 1.00 | [means.txt L17-L22 at e33e3eb4](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/rerun-line-rating/means.txt#L17-L22) |

## Considered Options

- **A flag for each way to select, such as pytest's `-k` and `-m`.** A tester learns each flag, where one language serves each command.
- **A fuzzy match of the name that a tester types.** A near match runs a wrong test, and no error shows it (judgement).
- **purba takes over oxitest's `-E`.** Its precedence differs from purba's. Its match takes a misspelled test. Its empty pick exits 0.
- **purba borrows the query language of another tool.** No probed language takes purba's id as a query for that test.
- **A folder marks a test file, and the name of the file is free.** It misses test files at the root of a project, and runs the helper files of a test folder.
- **Every public function of a test file is a test.** A test with a misspelled name runs, so its name stays wrong. purba refuses each helper that it cannot call.
- **A name near `test` gives a notice, and the run's exit code does not change.** A run in CI passes with a test that never ran.
- **purba prints the failures as one query, and keeps nothing.** The tester copies a long query and quotes it.
- **The `rerun` line leaves out a case that passed with an error under its line.** The tester fixes the failed case, and the command exits 0. The whole run still exits 4.
- **After a later run, an older `rerun` command runs the failures of that later run, with the older seed.** purba then runs a test that the tester did not ask for, and does not say so.
- **A test carries a tag as a decorator, `@purba.tag("slow")`.** A type checker reads it. A test imports `purba` for it. Each blind rater scored it above the comment on the tasks of a tag. The person chose the comment.
- **A fault of a `# purba:` comment shows in each file that a run reads, whether the query picks its test or not.** `purba 'tag(slow)'` would then name `slwo` on a test that the query does not pick. A run of one test would name each fault of the tests beside it. The person kept the scope that a suppression has.
- **purba says nothing about a registered tag that no test carries.** The tag stays in the table, and a query for it picks nothing.

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/LANDSCAPE.md`

**Area:** selection, query

**purba picks a test by its name, and a tester names the tests of a run with one [query](../../CONTEXT.md#query).**
A name needs no list beside it.
A tester can save one query and run it again.

```mermaid
flowchart TD
  query["the query: typed, an alias, read from .purba/failed.q, or none"] --> folder{"stage one: does a .gitignore of the project ignore the file or its folder, or is the file or its folder hidden?"}
  folder -- yes --> skipped["skipped"]
  folder -- no --> named{"does the name match a pattern of test-files?"}
  named -- no --> plain["not a test file"]
  named -- yes --> held{"does its path hold a character that no id can hold, or ::?"}
  held -- yes --> unnamed["project error: unnamed-path, when the query can pick a test there"]
  held -- no --> reach{"can the query pick a test of the file?"}
  reach -- no --> unread["not read"]
  reach -- yes --> platform{"does the query of this platform leave the file out?"}
  platform -- yes --> left["left out, and counted on a line"]
  platform -- "no, or the platform has no query" --> parsed{"stage two: does the file parse?"}
  parsed -- no --> broken["project error of the module"]
  parsed -- yes --> fn{"for each top-level function: does its name start with test?"}
  fn -- yes --> picked{"does the query pick the test?"}
  fn -- no --> near{"is its first word near test?"}
  near -- yes --> perr["project error: name-near"]
  near -- no --> helper["not a test"]
  picked -- no --> idle["not run"]
  picked -- yes --> refused{"does selection refuse the test?"}
  refused -- yes --> refusedline["its refused line, before any test runs"]
  refused -- no --> run["the run"]
  run -- "a case or a test file keeps the run from exit 0" --> failed[".purba/failed.q"]
  failed -. "purba @.purba/failed.q" .-> query
```

- **A run picks in two stages.** Stage one reads the paths of the files, and no file's text. Stage two parses only the files that stage one kept. So a run whose query names one file parses one file.
- **A [test file](../../CONTEXT.md#test-file) is a `.py` file whose name matches a pattern of `test-files`.** The [project's file](../../CONTEXT.md#projects-file) sets `test-files` under `[tool.purba]`. Its value lists patterns from a closed list: `test_*.py`, `*_test.py`, `tests.py` and `test.py`. A value that the project's file sets replaces the default, `test_*.py`, and does not add to it. No folder marks a test file.
- **A [test](../../CONTEXT.md#test) is a function at the top level of a test file, and its name starts with `test`.**
- **A function whose name is near `test` is a [project error](../../CONTEXT.md#project-error).** The function sits at the top level of a test file, and its name does not start with `test`. The first word of its name ends at its first `_`. That word is near `test`, as [purba names every name the fewest edits from an unknown word](purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md#decision-outcome) decides.
- **An edit changes, adds or drops one letter, or swaps two neighbours.** The check ignores case.
- **No suppression reaches the error of a name near `test`.** The function is no test, so its suppression sits above no test. [A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) makes such a suppression a fault. A helper that the check names takes another name.
- **The line of the error names its kind:** `<file>::<name> project error: [name-near] <name> is not a test, and its name is near the prefix test`. [A line names its kind in the glossary's words](a-line-names-its-kind-in-the-glossarys-words.md#decision-outcome) requires the kind. The words after the kind are the words that the raters scored.
- **The line prints before any test runs.** It keeps source order among the lines of the tests that selection refuses.
- **Stage one skips each file or folder that a `.gitignore` file of the project ignores, and each hidden file or folder.** It reads no global file of git, and no `.git/info/exclude`, so a file that only one machine holds changes no outcome. Outside git, it reads no `.gitignore` file.
- **A folder that stage one cannot read is a [project error](../../CONTEXT.md#project-error) of that folder.** The other files run.
- **A test file whose path holds a character that no id can hold, or `::`, is a [project error](../../CONTEXT.md#project-error).** An id ends its path at its first `::`. On the file's path, the error names the outermost folder whose name holds such a character or `::`. Where no folder name holds one, the error names the file. One error of a folder stands for each test file under it.
- **The line names each such character, or `::`, once:** `<path> project error: [unnamed-path] the path holds " ", which an id cannot hold; rename the file`. A folder's line ends with `rename the folder`. The raters scored the words of a file's line.
- **The line prints when the query can pick a test under its path.** The other files run. So the rerun of `.purba/failed.q` runs the other failures. That rerun does not print the line.
- **`purba` with no query runs each test file under the [root](../../CONTEXT.md#root).**

A query is the one way to name the tests of a run: `purba <query>`. No flag selects a test.

| term | names |
|---|---|
| `tests` | each test under the folder `tests` |
| `tests/test_a.py` | each test of that file |
| `tests/test_a.py::test_add` | that test |
| `tests/test_a.py::test_add::<case>` | that [case](../../CONTEXT.md#case), by [the name that binds it](an-id-spells-a-case-by-the-name-that-binds-it.md#decision-outcome) |
| `tag(slow)` | each test that carries the [tag](../../CONTEXT.md#tag) `slow` |
| `name(add)` | each test whose name holds `add` |
| `path(tests/**/db_*.py)` | each test of a file that the glob matches |
| `@.purba/failed.q` | the query that the file holds |

- **An id matches only whole parts.** `tests/test_a` names no file. The path of an id starts at the root.
- **An id holds each character that Python takes in a name.** So the rerun of `.purba/failed.q` reads `test_a·b`, `test_नमस्ते` and a blocked test of the class `TestA·B`. Python takes no operator of a query in a name, and no white space.
- **`!` binds tightest, then `&`, then `|`.** Parentheses group terms.
- **A term that names nothing is an [invocation error](../../CONTEXT.md#invocation-error).** No path, tag, name or alias that purba read matches such a term. The error names the nearest of its kind.

  A bare word of letters, digits, `_` and `-` names an id or an alias. Where the project holds an alias, the error of such a word names the nearest id or the nearest alias, whichever is nearer. On a tie, it names the alias. Where a test file that stage one left out could hold what the term names, the error counts the test files that the query reaches.
- **purba finds the nearest id part by part.** It measures the edit distance of the first part that differs.
- **A query that selects no test, while each term names something, prints only the count.** [CPython alone refuses a module that its compiler refuses](cpython-alone-refuses-a-module-that-its-compiler-refuses.md#decision-outcome) already prints a module with no test in this way.

  ```mermaid
  flowchart TD
    term{"does a term name nothing that purba read?"} -- yes --> invocation["invocation error, with the nearest name: exit 3"]
    term -- no --> pick{"does the query select a test?"}
    pick -- yes --> run["the run"]
    pick -- no --> count["only the count"]
  ```
- **A query nests at most 255 levels.** Each `(` of a group opens a level until its `)`, and each call of an alias opens a level, as each `@` does. Each `!` opens a level until the term after it ends. purba refuses a deeper text as an invocation error before the parser reads it.

  The aliases come from the project's file, so purba counts their levels as it expands them. A query that crosses 255 levels through an alias or a file is an invocation error. An alias that crosses them alone is a project error.
- **The part `query` writes purba's grammar on `winnow`, and takes the characters of a name from `unicode-ident`.** It turns the text of a query into a tree. Selection decides which tests the tree names. A test of the grammar builds two crates from outside purba. A test inside selection builds 82 crates from outside purba. `toml` already brings `winnow` into `Cargo.lock`, and ruff's parser brings `unicode-ident`, so the grammar adds no crate from outside purba.
- **A test's tag is a comment, `# purba: tag[<word>]`, on its own line directly above the test's first decorator, or above its `def` when it has none.** The comment sits among the test's suppressions. Selection reads it from the source, as it reads a suppression, so a test imports nothing for a tag. A test carries several tags by several comments. A fault of the comment is a fault of a `# purba:` comment, as [a suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) decides.
- **`[tool.purba.tags]` in the project's file registers each tag with its meaning, such as `slow = "takes over a second"`.** A tag takes its word from that table, as [the Rust/Python seam is a kit of pieces that a test imports and that fit together](the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#decision-outcome) decides for each name that the tester invents.

  A tag that the table does not hold is a project error of that test: `[tool.purba.tags] holds no tag "slwo"; did you mean "slow"?`. The same tag twice on one test is a project error of that test too. No suppression lets such a test run. When the module defines one test twice, a tag above each `def` counts once, as [a suppression above each counts once](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome). A tag with no meaning is a project error of the project's file.
- **A tag that the table registers and that no test carries is a project error of the project's file, and fails the run:** `no test carries the tag "flaky" of [tool.purba.tags]`. purba judges the table only in a run that reads each test file. It judges a suppression in the same way: only where it judged each test that the suppression reaches. A run leaves the table unjudged when its query or its platform leaves a test file out, or when a test file does not parse.
- **The project's file saves a query under a name in `[tool.purba.queries]`, as an [alias](../../CONTEXT.md#alias).** An alias takes an argument, as in Jujutsu and Mercurial: `"stable(x)" = "x & !tag(flaky)"`. purba reads a bare word as an alias first, and as an id only when no alias has that name.

  An alias that names itself, directly or through another alias, is a project error, because the project's file holds it. purba reads and checks each alias on each run, whether the query calls it or not. The name of an alias holds only letters, digits, `_` and `-`, and is never `name`, `path` or `tag`. An alias declares one parameter at most.
- **A run writes one query to `.purba/failed.q`, which names each case and each test file that keeps the run from exit 0.** The query holds the id of each case that failed, raised or timed out, and of each blocked test. It holds the id of each case with an error under its line. It holds the path of each test file with an error that blocks no test, such as a file that does not parse. The ids and the paths stand in the order of their lines.

  Below the count, the run prints `rerun 1 failed, 1 project error: purba @.purba/failed.q`, in the words of the count. [A run that fails prints the seed that repeats it](a-run-that-fails-prints-the-seed-that-repeats-it.md#decision-outcome) adds the seed of the run to that line.

  The query leaves out an error that belongs to no test file. Examples are a registered tag that no test carries, a folder that purba cannot read, and a path that no id can hold.

  A run with nothing to write removes `.purba/failed.q`. An interrupted run, and a run that stops before the tests, leave the file as it was. `.purba/` holds a `.gitignore` of `*`.
- **purba keeps the seed of the run that wrote `.purba/failed.q`, and refuses the file when the tester gives another seed.** The refusal is an invocation error, and its line names two ways to continue:

  ```text
  purba: invocation error: .purba/failed.q holds the failures of another run, with --random-seed 97, not 81: pass --random-seed 97 to run those, or give the id of a test in place of @.purba/failed.q to keep 81
  ```

  The refusal holds for `PURBA_RANDOM_SEED` too, and for an alias that names the file. When the tester gives no seed, a run of `@.purba/failed.q` draws a new one. The seed of the run that wrote the file stands in `.purba/failed.seed`. Without `.purba/failed.seed`, purba takes any seed. A run that writes `.purba/failed.q`, and in which no code of a test module ran, writes no seed.

  When an interrupt ends a run of `@.purba/failed.q`, that run can print a command with its new seed. If `.purba/failed.seed` exists, purba then adds that seed to it.
- **nextest and pytest keep such a record too.** purba differs from them in the form: its record is a query, which the tester can also type.
- **`@<file>` names the query that a file holds, and a relative path starts at the root.** A file that purba cannot read is an invocation error that names the file. A file whose text holds `@` is an invocation error too. After a run with no failure, `purba @.purba/failed.q` gives the error of a file that purba cannot read. The query of an alias may hold `@`, and purba reads the file only when the query calls the alias.
- **A run that cannot write or remove `.purba/failed.q` gives an invocation error.** The error takes the place of the count. The run prints the command that the tester typed, as [a run that fails prints the seed that repeats it](a-run-that-fails-prints-the-seed-that-repeats-it.md#decision-outcome) says.
- **`[tool.purba.platform]` picks the files of a run by platform.** Its keys are `linux` and `macos`. Another key is a project error that names the nearest key, when it is near, as [purba names every name the fewest edits from an unknown word](purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md#decision-outcome) decides.

  The value of each is a query of ids that stop at a file and of `path(…)` terms. A `tag(…)`, a `name(…)`, a call of an alias, an `@` or the id of a test there is a project error. A term there that names nothing is a project error too. Each run checks the query of each key, as it checks each alias.

  A run selects only what both its query and the query of its platform name. A platform with no key leaves no file out. A line counts each file that the run's query reaches and the platform's query leaves out. It stands above the first line of the run, as in `[tool.purba.platform] leaves out 2 files on linux`.
- **nextest moved its platform from a flag into its query.** purba differs: its platform is the system that runs the tests, not the build target, and the project's file holds its query.
- **The project's file alone sets `test-files`, `[tool.purba.platform]`, `[tool.purba.queries]` and `[tool.purba.tags]`.** Each changes which tests run, so none belongs to one machine or to one command.

No design decides a picker of tests in the terminal yet.

**Downside:**

- **A helper whose first word is near `test` takes another name.** The tester renames `text_format` to `format_text`, for example.
- **A misspelled test file runs no test, and purba says nothing.** `tset_lend.py` matches no pattern of a test file.
- **A test file in another convention runs no test, and purba says nothing.** `lend_test.py` matches no pattern of a test file, unless `test-files` lists `*_test.py`.
- **A file that matches a pattern outside the closed list runs no test, and purba says nothing.** `check_lend.py` matches none of the four patterns, so no value of `test-files` makes it a test file.
- **purba says nothing about a fault of a tag on a test that a run does not pick.** Four tests were to carry `smoke`, one through `# pruba: tag[smoke]`. On the prototype of a rating, `purba 'tag(smoke)'` printed `3 cases: 3 passed` and exited 0, as [tasks.txt L37-L40 at 67d800ca](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/tag-fault-lines-rating/tasks.txt#L37-L40) shows. A run that picks that test names the fault.
- **A run that leaves a test file out says nothing about a registered tag that no test carries.**
- **A run removes or replaces the failures of an earlier run.** A run of one test that passes removes them. The tester reruns those failures by their ids.
- **purba cannot tell apart two runs with the same seed.** Where CI gives the same seed to every run, an older `rerun` command runs the failures of the newer run.
- **Where `.purba/failed.seed` exists, a tester cannot run `.purba/failed.q` with a seed that it does not hold.** The tester can give the ids of those tests with another seed. Without `--random-seed`, each run draws a new seed.
- **A run with failures exits 3, not 1, where purba cannot write `.purba/`.** An integrator then reads an invocation error in place of a failed case.
- **An alias hides an id of the same name.** When the project names an alias `fast`, the tester names the folder `fast` as `path(fast/**)`.
- **purba owns the defects of its own grammar.** Each surveyed language drew fixes to its parser.

## Confirmation

`mise run test:rust` checks stage one in `crates/selection/tests/stage_one.rs`, and `mise run test:wheel` checks it in `tests/stage_one.bats`.
`mise run test:rust` checks `test-files` in `crates/selection/tests/test_files_dial.rs`, and `mise run test:wheel` checks it in `tests/test_files.bats`.
`mise run test:rust` checks a name near `test` in `crates/selection/tests/name_near.rs`, and `mise run test:wheel` checks it in `tests/name_near.bats`.
`mise run test:rust` checks the grammar in `crates/query/tests/parse.rs` and the query in `crates/selection/tests/query.rs`, and `mise run test:wheel` checks the query in `tests/query.bats`.
`mise run test:rust` checks the aliases in `crates/query/tests/alias.rs` and `crates/selection/tests/aliases.rs`, and `mise run test:wheel` checks them in `tests/aliases.bats`.
`mise run test:rust` checks `[tool.purba.platform]` in `crates/selection/tests/platform.rs`, and `mise run test:wheel` checks it in `tests/platform.bats`.

`mise run test:rust` checks the tags and `[tool.purba.tags]` in `crates/selection/tests/tag.rs`, and `mise run test:wheel` checks them in `tests/tag.bats`.
`mise run test:rust` checks `@` in `crates/query/tests/alias.rs` and the record of failures in `crates/command/tests/failed_q.rs`, and `mise run test:wheel` checks both in `tests/failed_q.bats`.
`mise run test:wheel` checks in `tests/seed.bats` the seed of `.purba/failed.q`. It checks there that each case and each test file with an error is in that file.

The pull request that builds each rule other than stage one adds its tests.

`mise run lint:order` refuses an order of design that still ranks selection.

[How does purba select the tests of a run?](https://github.com/kalonji-tools/purba/issues/1232) asks the question.
[What does a `rerun` command do, once a later run has replaced the failures that it names?](https://github.com/kalonji-tools/purba/issues/1912) decided the refusal.
[Does a run write `.purba/failed.q` when its only fault is a project error under a case that keeps its outcome?](https://github.com/kalonji-tools/purba/issues/1847) decided that a case with an error is in `.purba/failed.q`.
[A tester reads a line for each case](a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#decision-outcome) holds how a run starts and what it prints.
[`.config/shortlists.toml`](../../.config/shortlists.toml) holds the shortlists of `find-test-files` and `parse-test-query`.

## Evidence

- **[test-marker-survey](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/test-marker-survey/).** A survey of how tools mark a test file and a test, and what each marker costs. Probe scripts ran most tools on a small tree, and a script counted the markers in nine pinned suites.
- **[python-test-file-layouts](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/python-test-file-layouts/).** A table of each file in 18 pinned Python repositories whose name matches purba's or unittest's test pattern. Each row gives the file's shape, imports and root. A script parsed each tracked Python file with `ast`, and imported nothing from the repositories.
- **[marking-strategy-runs](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/marking-strategy-runs/).** The results of each marking strategy on nine pinned suites and on a probe project. A patched build of purba's own selection counted the suites, and imported or ran nothing in them. The prototype committed the predictions beside the counts before any strategy but the baseline existed in code.
- **[selection-query-survey](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/selection-query-survey/).** A survey of how runners select tests, and what a query language answers that a tag or id does not. Probe scripts ran most runners on a copy of their tests in an empty directory. Scripts counted the size of each language and the fixes it drew.
- **[query-language-survey](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/query-language-survey/).** A survey of ten query languages and fifteen crates that purba could use to select tests with one query. Probe scripts built most of them in an empty directory, and ran them there. Four languages rest on their documents or source alone.
- **[query-parser-comparison](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/query-parser-comparison/).** The results of one query language, built on pest and on chumsky, beside oxitest's own query parser. Each purba cell came from a run of a wheel. Each oxitest cell came from oxitest's query code, built alone. The prototype committed the predictions before the grammar existed.
- **[selection-forms-rating](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/selection-forms-rating/).** The report of a blind rating of three forms of selection, beside pytest and oxitest. They are a tag, the notice of a name near the prefix test, and the failures printed as one query. Three raters, each in a fresh context, ran each version and did each task of the prompt.
- **[unnamable-path-line-rating](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/unnamable-path-line-rating/).** The report of a blind rating of three lines that refuse a test file whose path no query can name. Three raters, each in a fresh context, scored three builds that differed only in that line, beside pytest and oxitest.
- **[test-id-character-survey](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/test-id-character-survey/).** A survey of which characters each part of a test's id can hold, and how runners keep an id typeable. It parsed each code point under four CPython builds, and compared pytest, cargo test, nextest, go test and Jest.
- **[tag-forms-rating](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/tag-forms-rating/).** The report of a blind rating of a tag in a comment beside a tag on the decorator. Three raters, each in a fresh context, scored both forms beside pytest's original and oxitest.
- **[tag-fault-lines-rating](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/tag-fault-lines-rating/).** The report of a blind rating of two lines, on a misspelled tag prefix and on an unused registered tag. Three raters, each in a fresh context, scored two wordings of each line beside pytest and oxitest. Before the raters ran, a script probed each version on the tasks of the two lines.
- **[rerun-line-rating](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/rerun-line-rating/).** The report of a blind rating of the `rerun` line, and of an older command. Beside it stand the agent's answers on [What does a `rerun` command do, once a later run has replaced the failures that it names?](https://github.com/kalonji-tools/purba/issues/1912) and [Does a run write `.purba/failed.q` when its only fault is a project error under a case that keeps its outcome?](https://github.com/kalonji-tools/purba/issues/1847), as they read on 2026-12-30. Three raters, each in a fresh context, scored each screen beside pytest and oxitest.
- **[test-file-layouts-research](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/test-file-layouts-research/).** The agent's resolution of [Which layouts of test files do Python projects use, such as Django's, and which of them does purba's selection miss?](https://github.com/kalonji-tools/purba/issues/1239), as it read on 2026-11-25. It sums up a research over 18 pinned repositories, among them Django, Flask and CPython, on a branch at `e94f4626`. In the Django group, 978 of the 995 files that match `test_*.py` or `*_test.py` hold only methods of a class.
- **[space-in-path-task](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/space-in-path-task/).** The agent's task [A test file whose path holds a space runs, and purba @.purba/failed.q then refuses every failure](https://github.com/kalonji-tools/purba/issues/1308), and the agent's correction of the spec on it, as they read on 2026-11-29 and 2026-11-30. On a wheel of `7c940b24`, the task shows that a path with a space makes the rerun of `.purba/failed.q` run no test. The correction adds a file name that holds `::` to the refusal, since its id names no test on a wheel of `95f51b82`.
- **[unnamable-character-task](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/unnamable-character-task/).** The agent's task [A test whose name holds a character that no id can hold runs, and purba @.purba/failed.q then refuses every failure](https://github.com/kalonji-tools/purba/issues/1323), and the agent's second correction of the spec on it, as they read on 2026-11-30. On a wheel of `5b656606`, the task shows that a test named `test_a·b` makes the rerun of `.purba/failed.q` run no test. The correction gives the commands and the output behind facts of the spec, such as the crates that `cargo tree` names at `ffb0d0bb`.
- **[typeable-id-decision](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/typeable-id-decision/).** The agent's resolution of [Which way keeps each id in .purba/failed.q typeable, for a test's name and a class?](https://github.com/kalonji-tools/purba/issues/1324), as it read on 2026-11-30. It decides that an id holds each character that Python takes in a name, through `unicode-ident`. Python refuses each operator of a query in a name, so the grammar needs no quotes.
- **[unicode-name-probes](../evidence/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query/unicode-name-probes/).** The agent's probes on the pull request [fix(query): an id holds each character of a Python name](https://github.com/kalonji-tools/purba/pull/1328), as they read on 2026-11-30. They run wheels of `8c8f152c` and `ffb0d0bb` on CPython 3.12.14, on tests whose names hold `·` or a Devanagari mark, and compare the output. Each of four mutants of `is_word` makes at least one test fail.
