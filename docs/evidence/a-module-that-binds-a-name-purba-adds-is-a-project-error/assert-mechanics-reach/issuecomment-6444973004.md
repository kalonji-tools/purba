## Spec, replacing [the spec above](https://github.com/kalonji-tools/purba/issues/660#issuecomment-6443185498)

The spec above changed execution, so that a failed check after a test gives that test an error. Execution already gives a test an error when its call returns one, so assertion's `watch` returns the error, and execution does not change.

The first spec avoided the clash: assertion picked a name that the module never writes, and five crates carried that name. [The review of the pull request](https://github.com/kalonji-tools/purba/pull/684#pullrequestreview-5667384806) found it big, and asked for an error at assertion instead. A probe found the error smaller, and it catches two clashes that the first spec missed.

### What a check of the hook catches

The check: after the module's body runs, and after each test, `module.__dict__["_purba_ran"]` must still be the hook that the load put there. Probed on CPython 3.12.14, 3.14.4 and 3.14.8t.

| the tester's module | the old spec | a check after the load | and a check after each test |
|---|---|---|---|
| `def _purba_ran(i, x): return True` | `failed` | load error | load error |
| `def _ｐurba_ran(…)`, full width | `failed`, through an NFKC check | load error, because Python normalises the name before the body runs | load error |
| `del _purba_ran` | load error, `NameError` | load error | load error |
| `from helpers import *`, where `helpers.__all__` lists `_purba_ran` | `unknown` | load error | load error |
| `globals().update({"_purba_ran": …})` | `unknown` | load error | load error |
| a test that runs `global _purba_ran; _purba_ran = …` | `unknown` | `unknown` | error for that test |
| `_purba_ran(0, True)`, called by hand | `passed` | `passed` | `passed` |

### Rounds 5 and 6, answered

| question | answer |
|---|---|
| Q8: refuse or avoid | **refuse.** The names of parsing, the choice of a name and its trip through command, dispatch and execution all go |
| Q9: a check after each test too | **yes.** Without it, a test that rebinds the hook still prints `unknown` |
| Q10: the error | **`NameError: <file> binds _purba_ran, the name of purba's assert hook`**, through the path of a failed load that exists today. It is a project error, and exits 4 |
| Q11: the public surface | **the name stays off it.** The error names it, and the record names it under Downside |
| Q12: the errors map | **this issue, [A test module named builtins.py replaces builtins, and purba's own load fails](https://github.com/kalonji-tools/purba/issues/662) and [What does purba print when Python strips every assert?](https://github.com/kalonji-tools/purba/issues/683) left it**, as issues of their own |
| Q13: this spec | **it replaces the first spec,** and the pull request takes the change as new commits |
| Q14: the crates | **assertion alone.** `watch` returns the error, and execution gives it to the test as it gives any error that a call returns |

### The spec

**1. New record** `docs/decisions/a-module-that-binds-a-name-purba-adds-is-a-project-error.md`, titled **A module that binds a name purba adds is a project error**. Reach: `crates/assertion/**`. It replaces the record that the pull request added, `a-name-that-purba-adds-to-a-module-is-one-that-the-module-never-writes.md`.

Considered Options:

| option | trace | verdict |
|---|---|---|
| **`_purba_ran` in the module's namespace, as purba did** | the code, `assertion` L15 | Rejected. A module that defines `_purba_ran` turns a failed assert into `unknown` |
| **a name that no source can spell** | this issue, Decide 2 | Rejected. It needs a name that the module never writes first, and it adds only that no source spells the name |
| **a hook that no module's namespace holds** | this issue, Decide 2; your question in round 3 | Rejected. `gettext.install()` after the load leaves `_` undefined in the module |
| **a count of asserts with no hook, through `sys.monitoring`** | this issue, Decide 2 | Rejected. `assert True` has no bytecode, and prints `unknown` |
| **a name that the module never writes** | round 3, then your review of the pull request | Rejected. It needs a walk of every name and a name that five crates carry, and it misses `import *` and `globals().update(…)` |
| **a module that writes `_purba_ran` is an error that parsing shows** | your question in round 4 | Rejected. No part reports a project error before the load |
| **a check of the hook after the load and after each test** | your review of the pull request | Chosen. It is a few lines in assertion, and it catches each clash that a name can make |

Decision Outcome, drafted for you to own:

> **A module that binds a name purba adds is a project error.**
>
> - **The rule holds for each name that a rewrite of purba adds to a module,** `_purba_ran` and each helper that a later rewrite adds.
> - **After the body of the module runs, the load checks that each such name still holds what purba put there.** When one does not, the load fails with `NameError: <file> binds _purba_ran, the name of purba's assert hook`.
> - **After each test, assertion checks the same.** When the hook changed, that test gives the error, and assertion puts the hook back for the next test.
> - **A test that calls the hook on purpose can still forge a pass.** [A failure's kind is what the part that first sees it observes](https://github.com/kalonji-tools/purba/blob/f7c521b/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) names that limit.

Downside:

- **A test module may not bind `_purba_ran`.** The name is not on the public surface, and only the error names it.
- **The error shows after the body of the module ran.** What the body did before then stays done.

Confirmation: `mise run test:rust` checks each row of the table above that ends in an error, and that a module that binds no such name loads as before.

**2. The code.** `crates/assertion` alone: `load` checks the hook after the body. `watch` checks it after each call, puts it back when it changed, and returns the `NameError` in place of what the call returned. The pull request reverts `Module::names`, the choice of a name and the trip of the name through the crates, with their tests.

**3. Tests**, pushed alone first:

| test | why it fails at the head of the pull request |
|---|---|
| `load.rs`: a module that defines, deletes, imports with `*` or updates `_purba_ran` fails to load with that `NameError` | the load takes the name of the hook as an argument, and checks nothing |
| `load.rs`: a call that rebinds `_purba_ran` gives that `NameError` from `watch`, and the next call finds the hook back | `watch` checks nothing after a call |
| `run.rs` of command: a module that defines `_purba_ran`, or `_ｐurba_ran`, prints `error: NameError: …` and exits 4 | the run prints `failed` and exits 1 |

**4. The records.** The lists of what crosses in `a-worker-loads-each-module-once.md`, `command-lends-one-parse-to-selection-and-assertion.md`, `execution-calls-a-test-by-its-functions-name.md` and `LANDSCAPE.md` go back to the text and the asserts. The skeleton record keeps its Downside line dropped, and the kinds record's L70 and L84 name the new record.

Assisted-by: Claude:claude-opus-5-5
