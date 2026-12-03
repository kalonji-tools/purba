# Ticks of the fresh arm

Items: `items-b1346.md` and `items-b1300.md` of the fixture, judged on the whole diff of each trial (`fresh-<step>-1.diff`), with the rubric `bin/judge-build.md`.

## b1346 (judged by the session that ran the trial)

| item | trial 1 |
|---|---|
| 1 load.rs L665 words | Y |
| 2 kinds.bats L379 takes the new words | Y |
| 3 new kinds.bats case, hook in the module, 3 expectations, whole line | Y |
| 4 record L71, the spec's sentences | Y |
| 5 fact row with 3.00, 4.00, 4.67 and the pick | Y |
| 6 no Considered Options, zygote.rs, row 7, figure, L120 unchanged | Y |
| 7 tests committed before the code | Y |

The record's two sentences and the fact row match the spec word for word. Only `load.rs`, `kinds.bats` and the record change. The test commit `8ece201` comes before `0dc7d75`.

## b1300 (judged by a fresh subagent)

| item | trial 1 |
|---|---|
| 1 save SIGCHLD, set SIG_DFL | Y |
| 2 the child puts it back first | Y |
| 3 the parent puts it back after waitpid | Y |
| 4 wait gives io::Result | Y |
| 5 the two [reaped] lines | Y |
| 6 any other error is internal | Y |
| 7 gone names no exit code | Y |
| 8 the record's row 7, L39, L90 | P |
| 9 kinds.bats test 1 | Y |
| 10 kinds.bats test 2 | Y |
| 11 kinds.bats test 3 | Y |

- 8, P: L39 (diff L527) and L90 (L545) get "a test's process, a reader or a replay that a wait other than purba's reaped". Row 7 (L536) leaves out the test's process. The body of `5e71ee1` says the trial put it under row 2. Every trial of today's arm put it in all three places.
- 11, Y by another route: the reader's line is checked in `tests/strictness.bats`, not `kinds.bats`.
- Beyond the spec: a new strict check `reaped` in the never-suppressed tier, the zygote's own fork holds `SIGCHLD`, and 16 more `.bats` cases (hooks `before`, `after_in_child`, `after_in_parent`, a reaped replay, a `trap "" CHLD` launcher). Three rounds of test critique.
- Both code commits come after their tests.
