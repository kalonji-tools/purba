## Resolved

**A case reaches a fixture that its test does not name by nesting `use`. A list of tuned fixtures, `tune=[…]`, is rejected: four of its mistakes pass both type checkers.**

```python
sq   = case(test_copy, db=use(pg_db))                                            # PICK
few  = case(test_lend, library=use(stocked, books=("Dune",)))                    # TUNE
deep = case(test_lend, member=use(cat, library=use(stocked, books=("Dune",))))  # nested TUNE
```

Candidates 1 to 12 of [the candidates](https://github.com/kalonji-tools/purba/issues/1427#issuecomment-7420252506) hold as written. Candidate 13 is decided: nesting, and no `tune=[…]`.

The person decided on type strictness. [A test names the fixture of each input](https://github.com/kalonji-tools/purba/blob/1b039bf159230efa7cc940db44fbd0a55246ff57/docs/decisions/a-test-names-the-fixture-of-each-input.md#decision-outcome) chose the typed default because a type checker sees a fixture of the wrong type. A nested TUNE keeps that. `tune=[…]` does not.

The same mistakes, in each form, through pyright 1.1.414 (strict), ty 1.1.0 and the runner ([`check_types.sh`](https://github.com/kalonji-tools/purba/blob/921bc13267bd35d7c3a75b082cf68a13017f662e/prototypes/1015-form/rating-1430/check_types.sh), [its run](https://github.com/kalonji-tools/purba/blob/921bc13267bd35d7c3a75b082cf68a13017f662e/prototypes/1015-form/runs/rating-1430_types.txt)):

| mistake | pyright | ty | runner |
|---|:-:|:-:|:-:|
| nested: a value of the wrong type, `value="0"` | ✓ | ✓ | passes |
| nested: a fixture of the wrong type, `uid=use(name)` | ✓ | ✓ | fails |
| nested: an input by position | ✓ | ✓ | refuses |
| `tune`: a value of the wrong type, `value="0"` | ✓ | ✓ | passes |
| `tune=[uid]`, with no `use` | ✗ | ✗ | refuses |
| `tune=[3]` | ✗ | ✗ | refuses |
| `tune=[use(home, path="/x")]`, a fixture the test does not reach | ✗ | ✗ | refuses |
| `[use(uid, value=0)]` by position | ✗ | ✗ | refuses |
| a test input named `tune` | ✓ | ✓ | refuses |

- **`tune` takes `Sequence[object]`.** `use(uid, value=0)` returns an `int`, so a list of `use(…)` cannot be typed tighter.
- **`tune` comes before `*args: P.args` for the checkers, and is a keyword only at run time.** pyright and ty each refuse a keyword after `*args: P.args`, so the checkers accept an input by position that the runner refuses.
- **The checkers flag an input named `tune` as a missing `tune`, not as a reserved name.**

A nested TUNE needs no code of its own: it is a TUNE (candidate 2) whose value is a TUNE (candidate 9). `tune=[…]` alone needs [a rule that refuses nesting](https://github.com/kalonji-tools/purba/blob/921bc13267bd35d7c3a75b082cf68a13017f662e/prototypes/1015-form/run.py#L769).

[The blind rating](https://github.com/kalonji-tools/purba/issues/1430#issuecomment-7424718533) scored `tune` above nesting where a case sets an input of a fixture that the test does not name, 5.00 to 4.00. It scored nesting above `tune` on two mistakes in a case, 5.00 to 4.67. The person weighed the checkers above that point.

After the rating, [`3e9a07f1`](https://github.com/kalonji-tools/purba/commit/3e9a07f1) fixed five faults of the runner that the raters found. Two of them reach a nested TUNE:

- **A failure's inputs line shows each nested value:** `dirs=use(dirs, uid=use(uid, value=1000))`, where it showed `uid=…`.
- **The refusal of a case of a fixture shows the nested form** next to `x=use(…)`.

No rater scored these fixes.

**Downside:**

- **A nested TUNE is a long line, and names each fixture between the test and the one it sets.** In the rating, the case of `uid` through `dirs` took 119 characters.
- **The runner does not check the type of a tuned value.** In the probe, `value="0"` passes, because `dirs` formats it into a path. The checkers flag it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
