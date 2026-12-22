## Resolved

This answer replaces [the first one](https://github.com/kalonji-tools/purba/issues/1010#issuecomment-6901669024). That answer dropped `before_each`, and made a stage the way to share an arrange that acts. A blind rating, as each form of [What is the Python form of an experiment?](https://github.com/kalonji-tools/purba/issues/967#issuecomment-6878863553) had, scored both below their alternatives.

**A test shares a setup through fixtures, and probes the states of a pipeline through stages. An assert is never reused.**
A fixture may use another fixture. A stage is an earlier case whose own state is under test, and whose product a later test takes. Each stage checks its own state, so a test probes each step of a pipeline, and never another test's checks.

```text
 @before(reset_logger)                        a reset: purba's decorator, on each test
 client: Client = use(client)                 a setup: a fixture, which may use() another
 ann ──────▶ books ─────▶ paid ─────▶ back    a pipeline: stages, each state under test
 sign_up     fill         checkout    refund  each act runs once: a fork tree
             wrong ✗ ──▶ ⊘ blocked: wrong failed
```

### Decide

When `case()` and `use` join the public surface:

1. **A chain runs as a fork tree.** Each stage's act runs once, and purba forks for its expectations and for each later stage. purba replays the chain instead when a thread other than the main one is alive after the act, when the chain reads a stock, or when the act left a file, socket or pipe open. This replaces the replay for each later case that [How do fixtures meet the cases and the chains of an experiment?](https://github.com/kalonji-tools/purba/issues/966#issuecomment-6865928954) chose.
2. **A stage that failed, or that purba refused, blocks each later stage.** The blocked line names the stage and what it did.
3. **A fixture shares a setup, and a stage probes a state.** A test may take a stage as the default of an input, `signed: Signed = use(ann)`, when the stage's state is itself under test. A fixture may act, and no expectation reads what its act did.
4. **A fixture may use another fixture,** as the default of its own parameter: `def client(app: Flask = use(make_app))`. Each fixture runs once in a case, so a test and a fixture that use one fixture share its value. purba refuses a cycle, and a parameter of a fixture without `use()`.
5. **A stage may come from another test module.** purba loads that module as it loads the test module, and every rule applies to it.
6. **`@before(fn)`, a decorator of purba on a test, replaces `before_each`.** It runs `fn()` at the start of each case of that test. A reader of the test sees it, as [a test carries only purba's own decorators](https://github.com/kalonji-tools/purba/blob/da00416/docs/decisions/a-test-carries-only-purbas-own-decorators.md#decision-outcome) asks, and the record has no mark for a module.
7. **No rule refuses a second act.** A pipeline of stages holds one act in each stage, and a test that holds two passes.

In the parts that exist now:

8. **Execution watches only the code of the test module,** as it does today. It also watches a `@contextmanager` function of the test module that a `with` of the test enters.
9. **An assert that runs inside a reading is refused.**
10. **A refusal for a line of a helper names the line of the test that calls the helper, and the line of the helper.**

### Measured

Three throwaway prototypes start from [prototype 980](https://github.com/kalonji-tools/purba/tree/9a9fa1592bcab1fd465a968c449d9e99bcbcbe1a/prototypes/980-rules-at-run-time).

| prototype | measured | result |
|---|---|---|
| [a fork tree for a chain](https://github.com/kalonji-tools/purba/tree/48aaede7b8b2e1e3fc3176d2014d07b220db6983/prototypes/1010-a-fork-tree) | 52 chain cases and 980's corpus, under replay and under the tree | same outcome for each case; 311 acts became 70; the same time when acts are cheap, 1.22 s against 0.50 s when one act sleeps 20 ms. Replay reported no real drift. On an act that reads `random`, replay caught the drift in 10 of 40 runs, and in 6 it passed a stage whose earlier stage failed. A product with an open file needed the third fallback. |
| [a stage as a default input](https://github.com/kalonji-tools/purba/tree/89315ce7598ecb8fc0f978983663f83404c49c85/prototypes/1010-d-use-stage) | 119 fixtures of flask, loguru and saleor | 29 to 47 fixtures act. A rule that a fixture makes one call refused 104 of them, 60 of which never act, and let 3 acts through. |
| [where test helpers live](https://github.com/kalonji-tools/purba/tree/48c63f806b158df3b8c7397bc72052e7d867f246/prototypes/1010-e-helper-scope) | 9 suites, 4338 tests, by `ast` | 45 tests (1.0 %) call a branching helper of another test module before their first assert, and 36 (0.8 %) an asserting one. Watching the test's folder watches 126 functions of the code under test in the 2 flat layouts. A `@contextmanager` helper of the test module is free today, in 30 tests. |

[The form](https://github.com/kalonji-tools/purba/tree/9328252/prototypes/1010-form) joins them, and [its benchmark](https://github.com/kalonji-tools/purba/blob/9328252/prototypes/1010-form/benchmark/README.md) holds three blind rounds, as round 5 of the form of an experiment had: a porter who read only the rules sheet, three raters for each file, shuffled letters, and round 5's prompt. Each score is a mean of weighted scores, 5 is best, and a score compares only within its round.

| round | pytest | oxitest | the form |
|---|--:|--:|--:|
| loguru, a reset in each signature | 4.15 | 3.88 | 3.50 |
| loguru, `@before` on each test | 4.05 | 3.38 | 3.53 |
| flaskr's `test_blog.py`, fixtures | 4.48 | 3.53 | 3.87 |
| flaskr's `test_blog.py`, stages | | | 3.08 |

Each rater ranked the flaskr port with fixtures first of the three ports, and the port with stages last. On a broken login the stage port shows 1 failure and 9 blocked cases that name the login, but it took 118 lines against 61, changed what two tests check, and added 4 checks. Every version caught each of 8 mutants of the app.

### Considered

| question | weighed | chosen |
|---|---|---|
| how a chain runs | a replay for each later case ([#966](https://github.com/kalonji-tools/purba/issues/966#issuecomment-6865928954)), a fork tree | the fork tree: the same outcomes, and it never contradicts itself |
| a stage that purba refused | the later stage runs (prototype 980), it is blocked | blocked |
| an arrange that acts | a fixture that acts (prototype 980), a fixture of one call, a stage that shares it | a fixture shares it, and a stage probes a state: the stage port ranked last, and the one-call rule refused fixtures that never act |
| a fixture that needs another | one value that holds both (both flaskr ports), a fixture that uses another | uses another: raters marked the bundle down |
| a reset before each case | `before_each` at the module's level ([#967](https://github.com/kalonji-tools/purba/issues/967#issuecomment-6878863553)), a fixture in each signature, a decorator on each test | the decorator: the reset in each signature scored 3.50, and the record has no mark for a module |
| which code execution watches | the test module (`main`), the test's file or folder (prototype 980) | the test module: the folder holds the code under test in a flat layout |
| a `@contextmanager` helper | free (`main`), watched | watched |
| one act in each test, as [Microsoft's guidance](https://learn.microsoft.com/en-us/dotnet/core/testing/unit-testing-best-practices) asks | no rule, a rule | no rule |
| an assert inside a reading | the case fails on the helper's assert (`main`), refused | refused |
| the line of a refusal in a helper | the helper's line (`main`), both lines | both lines |
| a stage of another test module | replayed without its rules (the second prototype), loaded with every rule | every rule |

### What it leaves

- **The rules that refuse ordinary Python.** Each of the six loguru raters counted at least one of them: a `try` in the act, and an expected value that a test computes or names. They are the rules that [Which rules of the form does purba check while a case runs, rather than read from a test's code?](https://github.com/kalonji-tools/purba/issues/980#issuecomment-6883347300) and [What is the Python form of an experiment?](https://github.com/kalonji-tools/purba/issues/967#issuecomment-6878863553) chose, and this question did not weigh them.
- **A part of a product as an input,** such as `ann.product.shop`. The prototypes refuse the whole module at its import.
- **Kept in mind.** Two acts in one test, under one act. A fixture whose act no expectation reads. A drift that only a replay shows, under same code, same result. A branching or asserting helper of another module, under what execution leaves unwatched.

Assisted-by: Claude:claude-opus-5-5
