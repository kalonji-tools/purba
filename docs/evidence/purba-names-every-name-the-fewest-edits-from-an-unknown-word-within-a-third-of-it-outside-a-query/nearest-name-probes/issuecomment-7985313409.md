## Probe: the tests that one cutoff at the fourteen sites flips

**Head:** [`689fd9fb`](https://github.com/kalonji-tools/purba/commit/689fd9fbeac5af364e43794fbb767ad700b144e4), the prototype of [the blind rating](https://github.com/kalonji-tools/purba/issues/1732#issuecomment-7982652567): `main` at `f1fcc80f`, with one finder in `purba-errors` at the fourteen sites. The build takes rustc's edits and each tied name.

```
$ export PURBA_NEAR_METRIC=rustc PURBA_NEAR_TIE=each
$ cargo test --all-targets --no-fail-fast     # with LD_LIBRARY_PATH as mise run test:rust sets it
717 passed, 18 failed
$ mise run test:wheel                         # wheels built from this head
542 of 553 ok, 11 not ok
```

Each row gives the line on `main`, as the test pins it, and the line of this build. A line number is that of the assertion, or of the `@test` in bats. 29 tests flip, in five groups.

**A. The spec predicts it (10).**

| test | `main` | this build |
|---|---|---|
| config `environment.rs` L91 | `PURBA_WORK` is ignored | `PURBA_WORK is no variable of purba; the nearest is PURBA_WORKERS` |
| config `project.rs` L118, L145 | `nearest` and `close` answer | the two functions leave configuration |
| selection `known_failure.rs` L320, `tag.rs` L524 | a prefix two edits from `purba:` runs its test | refused |
| selection `tag.rs` L275 | `holds no tag "a.b"; did you mean "slow"?` | `holds no tag "a.b"` |
| selection `test_files_dial.rs` L101, `test_files.bats` L155 | `test*.py`: `the nearest is test_*.py` | `the nearest is test_*.py, tests.py or test.py` |
| `test_files.bats` L199 | `7`: `the nearest is test.py` | `the nearest is`, and nothing after it: the prototype keeps the clause where the spec drops it |
| `use_refused.bats` L227 | `autx`: `did you mean author?` | `entry takes title, author` |

**B. A far word loses a poor guess (8).**

| test | `main` | this build |
|---|---|---|
| config `gather.rs` L67 | `timeout …; the nearest is workers` | `timeout under [tool.purba] is no setting of purba` |
| config `project.rs` L69 | `queries …; the nearest is workers` | no name |
| `test_files.bats` L276 | `workers …; the nearest is queries` | no name |
| selection `aliases.rs` L219, `platform.rs` L190, `aliases.bats` L113 | `fsat` or `fast`: `the nearest is tests` | no name |
| `tag.bats` L186, L200 | `slow`: `did you mean "network"?`; `flaky`: `did you mean "slow"?` | no name |

**C. A term of a query loses a good name (9).**

| test | `main` | this build |
|---|---|---|
| selection `platform.rs` L167, `platform.bats` L184 | `path(tests/othr_system/**) names no test file; the nearest is tests/other_system/test_o.py` | no name |
| selection `query.rs` L364 | `path(tests/*_x.py) …; the nearest is tests/test_a.py` | no name |
| selection `query.rs` L465 | `path(tests/test_a*_long_suffix.py) …; the nearest is tests/x/test_c.py` | no name |
| selection `query.rs` L138 | `tests/test_a names no test; the nearest is tests/test_a.py` | `…; the nearest is tests` |
| selection `tag.rs` L242 | `tests/absent.py …; the nearest is tests/test_a.py` | `…; the nearest is tests` |
| selection `platform.rs` L276, `platform.bats` L134 | `name(test_o) …; the nearest name is test_add` | no name |
| selection `query.rs` L603 | `name(ADD) …; the nearest name is test_add` | no name |

A path is measured whole, or by its first part that differs. A third of the typed word allows fewer edits than such a part or path needs.

**D. A key of one letter gains a name (1).** `strictness.bats` L1084: `typo (line 8) gives m, which is no input of test_unknown_key: test_unknown_key takes n` becomes `…: did you mean n?`. Rustc's cutoff allows one edit to a word of five letters or fewer.

**E. A key loses a fair name (1).** `test_files.bats` L288: `plates under [tool.purba] is no setting of purba; the nearest is platform` loses its clause. `plates` is four edits from `platform`, and six letters allow two.

Assisted-by: Claude:claude-opus-5-5

