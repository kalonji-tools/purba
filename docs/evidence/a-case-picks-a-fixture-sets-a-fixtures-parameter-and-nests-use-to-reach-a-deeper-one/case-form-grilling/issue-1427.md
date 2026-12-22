## Question

**What form does a case take to pick a fixture or set a fixture's input?**

```python
sq  = case(test_copy, db=use(sqlite_db))                      # PICK: the case chooses which fixture
few = case(test_lend, lib=use(stocked, books=("Dune",)))      # TUNE: the case sets an input of the fixture

@cases("sqlite", "pg")                                        # FAN OUT, refused: the test's line
def db() -> Db: ...                                           # hides that it runs twice
```

Each form above is a sketch. This grilling decides the form of each.

## Facts

- In [#1424](https://github.com/kalonji-tools/purba/issues/1424), on 2026-12-04, the person agreed that a case may PICK a fixture and TUNE a fixture's input, and that purba refuses FAN OUT.
- [The research of #1424](https://github.com/kalonji-tools/purba/blob/504ca730/research/case-and-fixtures.md) found no runner that gives PICK, TUNE and FAN OUT in a form that a type checker checks and that the test's own line shows. rstest comes nearest, with no FAN OUT. A pytest case whose name is a fixture's name replaces the fixture in silence.
- [The resolution of #966](https://github.com/kalonji-tools/purba/issues/966#issuecomment-6865928954), Decide 1, says: "No cell of a case flows into a fixture." TUNE contradicts this line. This grilling reopens it.
- [The 1015 runner](https://github.com/kalonji-tools/purba/blob/107b09a6/prototypes/1015-form/run.py#L877) accepts a fixture on a case line, `case(test, x=use(factory))`, but no probe, example or benchmark of the 1015 form writes one.
- [A form that a tester meets is rated blind before it is decided](https://github.com/kalonji-tools/purba/blob/fd088f24/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md#decision-outcome).

## Decide

1. The form of PICK.
2. The form of TUNE.
3. Whether the line of #966 "No cell of a case flows into a fixture" is overruled.
4. What purba says when it refuses FAN OUT.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
