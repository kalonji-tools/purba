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
| in 9 pinned suites, a folder marker alone misses 17 of 189 test files, and catches 141 other files | [`research/selection-test-markers.md` L14](https://github.com/kalonji-tools/purba/blob/93af24df/research/selection-test-markers.md?plain=1#L14) |
| over 18 repositories, `*_test.py` names 2 files, and neither holds a test that purba can run; `tests.py` names 225, and 223 hold only methods of a class | [Which layouts of test files do Python projects use?](https://github.com/kalonji-tools/purba/issues/1239#issuecomment-7160743608), counted from [`files.tsv.gz`](https://github.com/kalonji-tools/purba/blob/e94f4626878baf96cee3482cf4bfc2684b80d213/research/test-layouts/files.tsv.gz) |
| when every public function of a test file is a test, the misspelled `tset_checkout` runs and passes, and purba refuses 956 helpers that it cannot call | [`proto/1229/RESULTS.md` L63 and L103](https://github.com/kalonji-tools/purba/blob/41daeb4e/proto/1229/RESULTS.md?plain=1#L63-L103) |
| a check for a name one edit from `test` finds no function in the 189 test files | [`proto/1229/RESULTS.md` L97](https://github.com/kalonji-tools/purba/blob/41daeb4e/proto/1229/RESULTS.md?plain=1#L97) |
| nextest 0.9.25 deprecated `--platform-filter` for `-E 'platform(...)'`; its reference says that "developers can learn the query language once and use it everywhere" | [nextest's changelog L2067-L2068](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.149/site/src/changelog.md#L2067-L2068), [filtersets L19-L23](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.149/site/src/docs/filtersets/reference.md#L19-L23) |
| Jujutsu and Mercurial save a query as an alias that takes an argument | [Jujutsu's `revsets.md` L596-L602](https://github.com/jj-vcs/jj/blob/v0.47.1/docs/revsets.md#L596-L602), [Mercurial's `revisions.txt`](https://foss.heptapod.net/mercurial/mercurial-devel/-/blob/7.1.2/mercurial/helptext/revisions.txt), L162 to L165 |
| nextest and pytest rerun the failures of a run from a record that they wrote | [nextest's `rerun.md` L9-L13](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.149/site/src/docs/features/record-replay-rerun/rerun.md#L9-L13), [pytest's `cache.rst` L13-L18](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/how-to/cache.rst#L13-L18) |
| each query language drew fixes to its parser; pytest fails at 500 levels of parentheses, and Go's parser of `//go:build` lines drew CVE-2024-34158 | [`research/selection-queries.md` L16](https://github.com/kalonji-tools/purba/blob/e362ebed/research/selection-queries.md?plain=1#L16) |
| no probed language takes the id `store::migrate`, and a grammar written for purba parses it unchanged in each of five parser crates | [`research/selection-languages.md` L9](https://github.com/kalonji-tools/purba/blob/bbb57b1c/research/selection-languages.md?plain=1#L9) |
| oxitest's `-E` gives `&` and `\|` the same rank | [`research/selection-queries.md` L15](https://github.com/kalonji-tools/purba/blob/e362ebed/research/selection-queries.md?plain=1#L15) |
| oxitest reads `tag(db) \| tag(slow) & !tag(db)` as 4 tests where purba's grammar reads 7; it picks a misspelled test by a part of its name, and exits 0 on an empty pick | [`proto/1230/RESULTS.md` L7 and L43](https://github.com/kalonji-tools/purba/blob/e61910fc/proto/1230/RESULTS.md?plain=1#L7-L43) |
| pest and chumsky pick the same tests in every row with the depth limit on | [`proto/1230/RESULTS.md` L6](https://github.com/kalonji-tools/purba/blob/e61910fc/proto/1230/RESULTS.md?plain=1#L6) |
| with the limit off, on a debug build, the shallowest failure measured is 3000 levels of `(` on pest | [`proto/1230/RESULTS.md` L152](https://github.com/kalonji-tools/purba/blob/e61910fc/proto/1230/RESULTS.md?plain=1#L152) |
| the shell refuses a query of 10000 ids, about 390 KB: "Argument list too long" | [`proto/1230/RESULTS.md` L74](https://github.com/kalonji-tools/purba/blob/e61910fc/proto/1230/RESULTS.md?plain=1#L74) |
| in one blind round, which compares only with itself, with 5 as best: a tag scores 3.67 beside pytest's 3.67 and oxitest's 2.33; the line for a name near `test` scores 4.67 beside oxitest's 4.00 and pytest's 1.00; the failures printed as one query score 3.00 beside pytest's 4.00 and oxitest's 5.00 | [`proto/1231/README.md` L14-L16](https://github.com/kalonji-tools/purba/blob/6266c8a1/proto/1231/README.md?plain=1#L14-L16) |
| raters scored against the line for a name near `test` that the run still exits 0; against the printed query, they scored its 105 to 120 characters to copy and quote, that purba keeps nothing, and that the shell refused it without quotes | [`proto/1231/README.md` L21-L22](https://github.com/kalonji-tools/purba/blob/6266c8a1/proto/1231/README.md?plain=1#L21-L22) |
| an id holds only letters, digits, `_`, `-`, `.`, `/`, `:`, `[` and `]`, and stage one took any `.py` file whose name starts with `test_`; so a failure in `test_a b.py` made the rerun of `.purba/failed.q` refuse every failure | [query `lib.rs` L192-L195](https://github.com/kalonji-tools/purba/blob/a76e5924/crates/query/src/lib.rs#L192-L195), [`pattern.rs` L42-L46](https://github.com/kalonji-tools/purba/blob/a76e5924/crates/selection/src/pattern.rs#L42-L46), [the probe at `7c940b24`](https://github.com/kalonji-tools/purba/issues/1308) |
| an id ends its path at its first `::`, so a failure in `test_a::b.py` did the same | [selection `query.rs` L417-L421](https://github.com/kalonji-tools/purba/blob/a76e5924/crates/selection/src/query.rs#L417-L421), [the probe at `95f51b82`](https://github.com/kalonji-tools/purba/issues/1308#issuecomment-7273175685) |
| in one blind round, which compares only with itself, with 5 as best: the line that refuses such a file scores 2.00, 3.00 and 3.00 in three forms, beside pytest's 5.00 and oxitest's 4.00; two of three raters rank the form with a tag above the form without a tag | [`proto/1306/README.md` L16 and L29](https://github.com/kalonji-tools/purba/blob/c1cd06fc/proto/1306/README.md?plain=1#L16-L29) |
| after `test`, Python takes 1,122 to 1,140 characters in a name, by version, that an id could not hold; nearly all are combining marks, such as the virama of `test_नमस्ते` | [`research/test-id-characters.md` L70-L85](https://github.com/kalonji-tools/purba/blob/e52f9ca9/research/test-id-characters.md?plain=1#L70-L85) |
| a failure of `def test_a·b():`, or a blocked test in the class `TestA·B`, made the rerun of `.purba/failed.q` refuse every failure | [the probe at `5b656606`](https://github.com/kalonji-tools/purba/issues/1323), [`research/test-id-characters.md` L112-L131](https://github.com/kalonji-tools/purba/blob/e52f9ca9/research/test-id-characters.md?plain=1#L112-L131) |
| none of five other runners writes its record of failures as input that the tester types, and none quotes an id in its own grammar | [`research/test-id-characters.md` L18-L20](https://github.com/kalonji-tools/purba/blob/e52f9ca9/research/test-id-characters.md?plain=1#L18-L20) |
| ruff's parser takes the characters of a name through `unicode-ident`, and binds the name in NFKC | [`research/test-id-characters.md` L53-L57](https://github.com/kalonji-tools/purba/blob/e52f9ca9/research/test-id-characters.md?plain=1#L53-L57) |
| Python refuses each operator of a query and white space in a name; `unicode-ident` 1.0.24 takes `·` and the virama, and refuses each operator of a query | [Which way keeps each id in .purba/failed.q typeable, for a test's name and a class?](https://github.com/kalonji-tools/purba/issues/1324#issuecomment-7277543944) |
| with `is_word` widened by `unicode-ident`, the rerun of `.purba/failed.q` ran `test_a·b` and `test_नमस्ते` beside another failure, and printed the refusal of `TestA·B::test_x` again | [the probes at `ffb0d0bb`](https://github.com/kalonji-tools/purba/pull/1328#issuecomment-7279029085) |
| with `unicode-ident`, `cargo tree -e normal,dev` names 2 crates from outside purba for `purba-query` and 82 for `purba-selection`; `toml` brings `winnow` into `Cargo.lock`, and ruff's parser brings `unicode-ident` | [the output at `ffb0d0bb`](https://github.com/kalonji-tools/purba/issues/1323#issuecomment-7279061350) |
| in one blind round, which compares only with itself, with 5 as best: on the five tasks of a tag, each rater's sum put a tag on the decorator above a tag in a comment, 20 · 20 · 20 against 19 · 18 · 17, and a misspelled `# purba:` prefix dropped the tag in silence | [`proto/1347/README.md` L14-L27](https://github.com/kalonji-tools/purba/blob/f3c6769ac5e0b0673be2611eacbccef3e87e0c99/proto/1347/README.md?plain=1#L14-L27) |
| in one blind round, which compares only with itself, with 5 as best: the line of a registered tag that no test carries scores 4.67 in both of its wordings, beside pytest's 2.00 and oxitest's 1.33 | [`proto/1352/README.md` L15](https://github.com/kalonji-tools/purba/blob/67d800cad647bb5b03df34688dfbf18b3d29c429/proto/1352/README.md?plain=1#L15) |

## Considered Options

- **A flag for each way to select, such as pytest's `-k` and `-m`.** A tester learns each flag, where one language serves each command.
- **A fuzzy match of the name that a tester types.** A near match runs a wrong test, and no error shows it (judgement).
- **purba takes over oxitest's `-E`.** Its precedence differs from purba's. Its match takes a misspelled test. Its empty pick exits 0.
- **purba borrows the query language of another tool.** No probed language takes purba's id as a query for that test.
- **A folder marks a test file, and the name of the file is free.** It misses test files at the root of a project, and runs the helper files of a test folder.
- **Every public function of a test file is a test.** A test with a misspelled name runs, so its name stays wrong. purba refuses each helper that it cannot call.
- **A name near `test` gives a notice, and the run's exit code does not change.** A run in CI passes with a test that never ran.
- **purba prints the failures as one query, and keeps nothing.** The tester copies a long query and quotes it.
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
  fn -- no --> near{"is its first word at most one edit from test?"}
  near -- yes --> perr["project error: name-near"]
  near -- no --> helper["not a test"]
  picked -- no --> idle["not run"]
  picked -- yes --> refused{"does selection refuse the test?"}
  refused -- yes --> refusedline["its refused line, before any test runs"]
  refused -- no --> run["the run"]
  run -- "a case fails or raises, or an error blocks it" --> failed[".purba/failed.q"]
  failed -. "purba @.purba/failed.q" .-> query
```

- **A run picks in two stages.** Stage one reads the paths of the files, and no file's text. Stage two parses only the files that stage one kept. So a run whose query names one file parses one file.
- **A [test file](../../CONTEXT.md#test-file) is a `.py` file whose name matches a pattern of `test-files`.** The [project's file](../../CONTEXT.md#projects-file) sets `test-files` under `[tool.purba]`. Its value lists patterns from a closed list: `test_*.py`, `*_test.py`, `tests.py` and `test.py`. A value that the project's file sets replaces the default, `test_*.py`, and does not add to it. No folder marks a test file.
- **A [test](../../CONTEXT.md#test) is a function at the top level of a test file, and its name starts with `test`.**
- **A function whose name is near `test` is a [project error](../../CONTEXT.md#project-error).** The function sits at the top level of a test file, and its name does not start with `test`. The first word of its name ends at its first `_`. That word is at most one edit from `test`.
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
| `tests/test_a.py::test_add::<case>` | that [case](../../CONTEXT.md#case), when the AST names it |
| `tag(slow)` | each test that carries the [tag](../../CONTEXT.md#tag) `slow` |
| `name(add)` | each test whose name holds `add` |
| `path(tests/**/db_*.py)` | each test of a file that the glob matches |
| `@.purba/failed.q` | the query that the file holds |

- **An id matches only whole parts.** `tests/test_a` names no file. The path of an id starts at the root.
- **An id holds each character that Python takes in a name.** So the rerun of `.purba/failed.q` reads `test_a·b`, `test_नमस्ते` and a blocked test of the class `TestA·B`. Python takes no operator of a query in a name, and no white space.
- **`!` binds tightest, then `&`, then `|`.** Parentheses group terms.
- **A term that names nothing is an [invocation error](../../CONTEXT.md#invocation-error).** No path, tag, name or alias that purba read matches such a term. The error names the nearest of its kind. A bare word of letters, digits, `_` and `-` names an id or an alias. Where the project holds an alias, the error of such a word names the nearest id or the nearest alias, whichever is nearer. On a tie, it names the alias. Where a test file that stage one left out could hold what the term names, the error counts the test files that the query reaches.
- **purba finds the nearest id part by part.** It measures the edit distance of the first part that differs.
- **A query that selects no test, while each term names something, prints only the count.** [CPython alone refuses a module that its compiler refuses](cpython-alone-refuses-a-module-that-its-compiler-refuses.md#decision-outcome) already prints a module with no test in this way.

  ```mermaid
  flowchart TD
    term{"does a term name nothing that purba read?"} -- yes --> invocation["invocation error, with the nearest name: exit 3"]
    term -- no --> pick{"does the query select a test?"}
    pick -- yes --> run["the run"]
    pick -- no --> count["only the count"]
  ```
- **A query nests at most 255 levels.** Each `(` of a group opens a level until its `)`, and each call of an alias opens a level, as each `@` does. Each `!` opens a level until the term after it ends. purba refuses a deeper text as an invocation error before the parser reads it. The aliases come from the project's file, so purba counts their levels as it expands them. A query that crosses 255 levels through an alias or a file is an invocation error. An alias that crosses them alone is a project error.
- **The part `query` writes purba's grammar on `winnow`, and takes the characters of a name from `unicode-ident`.** It turns the text of a query into a tree. Selection decides which tests the tree names. A test of the grammar builds two crates from outside purba. A test inside selection builds 82 crates from outside purba. `toml` already brings `winnow` into `Cargo.lock`, and ruff's parser brings `unicode-ident`, so the grammar adds no crate from outside purba.
- **A test carries a tag in a comment, `# purba: tag[<word>]`, on its own line directly above the `def` or its first decorator.** The comment sits among the test's suppressions. Selection reads it from the source, as it reads a suppression, so a test imports nothing for a tag. A test carries several tags by several comments. A fault of the comment is a fault of a `# purba:` comment, as [a suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) decides.
- **`[tool.purba.tags]` in the project's file registers each tag with its meaning, such as `slow = "takes over a second"`.** A tag takes its word from that table, as [the Rust/Python seam is a kit of pieces that a test imports and that fit together](the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#decision-outcome) decides for each name that the tester invents. A tag that the table does not hold is a project error of that test: `[tool.purba.tags] holds no tag "slwo"; did you mean "slow"?`. The same tag twice on one test is a project error of that test too. No suppression lets such a test run. When the module defines one test twice, a tag above each `def` counts once, as [a suppression above each counts once](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome). A tag with no meaning is a project error of the project's file.
- **A tag that the table registers and that no test carries is a project error of the project's file, and fails the run:** `no test carries the tag "flaky" of [tool.purba.tags]`. purba judges the table only in a run that reads each test file. It judges a suppression in the same way: only where it judged each test that the suppression reaches. A run leaves the table unjudged when its query or its platform leaves a test file out, or when a test file does not parse.
- **The project's file saves a query under a name in `[tool.purba.queries]`, as an [alias](../../CONTEXT.md#alias).** An alias takes an argument, as in Jujutsu and Mercurial: `"stable(x)" = "x & !tag(flaky)"`. purba reads a bare word as an alias first, and as an id only when no alias has that name. An alias that names itself, directly or through another alias, is a project error, because the project's file holds it. purba reads and checks each alias on each run, whether the query calls it or not. The name of an alias holds only letters, digits, `_` and `-`, and is never `name`, `path` or `tag`. An alias declares one parameter at most.
- **A run in which a case fails or raises, or an error blocks a case, writes its failures as one query to `.purba/failed.q`.** The query holds the id of each case that failed or raised and of each blocked test, in the order of their lines. Below the count, the run prints `rerun 1 failed, 2 blocked: purba @.purba/failed.q`, in the words of the count. A run with no failure removes the file. An interrupted run, and a run that stops before the tests, leave the file as it was. `.purba/` holds a `.gitignore` of `*`.
- **nextest and pytest keep such a record too.** purba differs from them in the form: its record is a query, which the tester can also type.
- **`@<file>` names the query that a file holds, and a relative path starts at the root.** A file that purba cannot read is an invocation error that names the file. A file whose text holds `@` is an invocation error too. After a run with no failure, `purba @.purba/failed.q` gives the error of a file that purba cannot read. The query of an alias may hold `@`, and purba reads the file only when the query calls the alias.
- **A run that cannot write or remove `.purba/failed.q` gives an invocation error.** The error takes the place of the count.
- **`[tool.purba.platform]` picks the files of a run by platform.** Its keys are `linux` and `macos`. Another key is a project error that names the nearest key. The value of each is a query of ids that stop at a file and of `path(…)` terms. A `tag(…)`, a `name(…)`, a call of an alias, an `@` or the id of a test there is a project error. A term there that names nothing is a project error too. Each run checks the query of each key, as it checks each alias. A run selects only what both its query and the query of its platform name. A platform with no key leaves no file out. A line counts each file that the run's query reaches and the platform's query leaves out. It stands above the first line of the run, as in `[tool.purba.platform] leaves out 2 files on linux`.
- **nextest moved its platform from a flag into its query.** purba differs: its platform is the system that runs the tests, not the build target, and the project's file holds its query.
- **The project's file alone sets `test-files`, `[tool.purba.platform]`, `[tool.purba.queries]` and `[tool.purba.tags]`.** Each changes which tests run, so none belongs to one machine or to one command.

Each of these waits for another design.

| what | the design that decides it |
|---|---|
| how an id spells a case, in the characters of an id | fixtures |
| a picker of tests in the terminal | none yet |

**Downside:**

- **A helper whose first word is one edit from `test` takes another name.** The tester renames `text_format` to `format_text`, for example.
- **A misspelled test file runs no test, and purba says nothing.** `tset_lend.py` matches no pattern of a test file.
- **A test file in another convention runs no test, and purba says nothing.** `lend_test.py` matches no pattern of a test file, unless `test-files` lists `*_test.py`.
- **A file that matches a pattern outside the closed list runs no test, and purba says nothing.** `check_lend.py` matches none of the four patterns, so no value of `test-files` makes it a test file.
- **purba says nothing about a fault of a tag on a test that a run does not pick.** Four tests were to carry `smoke`, one through `# pruba: tag[smoke]`. On [the prototype of a rating](https://github.com/kalonji-tools/purba/blob/67d800cad647bb5b03df34688dfbf18b3d29c429/proto/1352/ratings/probes/tasks.txt?plain=1#L37-L40), `purba 'tag(smoke)'` printed `3 cases: 3 passed` and exited 0. A run that picks that test names the fault.
- **A run that leaves a test file out says nothing about a registered tag that no test carries.**
- **A run with no failed case removes the failures of an earlier run.** A run of one test that passes removes them, and so does a run whose only error is a module that does not parse. The tester reruns those failures by their ids.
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

The pull request that builds each rule other than stage one adds its tests.

`mise run lint:order` refuses an order of design that still ranks selection.

[How does purba select the tests of a run?](https://github.com/kalonji-tools/purba/issues/1232) asks the question.
[A tester reads a line for each case](a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#decision-outcome) holds how a run starts and what it prints.
[`.config/shortlists.toml`](../../.config/shortlists.toml) holds the shortlists of `find-test-files` and `parse-test-query`.
