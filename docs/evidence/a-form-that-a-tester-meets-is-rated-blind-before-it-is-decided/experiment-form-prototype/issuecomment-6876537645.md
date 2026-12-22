## Prototype 2, measured

Prototype 2 is a new form, designed from [what prototype 1 taught](https://github.com/kalonji-tools/purba/blob/6591a105b6145c3c4afd40114d8e2085405401c1/prototypes/967-python-form/LEARNINGS.md), and not an edit of it: [`prototypes/967-python-form-2/`](https://github.com/kalonji-tools/purba/tree/dc2cbf4a518e195bf5e32d675b12e89736086cd7/prototypes/967-python-form-2) on the throwaway branch `proto/967-python-form-2`.
An experiment is a function: its parameters are the inputs, and its body is the act, a straight line of calls. A case is a typed call of it, on one line.
An agent that read only the rules sheet ported the same loguru test, and three new blind raters scored it beside pytest and oxitest.
It came close to oxitest and below pytest, and one rater of three put it above oxitest. Its weak points are what a tester must learn, and a test of code inside `except`.
So this issue stays open. A third prototype starts from oxitest's API, under the strictness of the shape that this map decided.

- [`STRATEGY.md`](https://github.com/kalonji-tools/purba/blob/dc2cbf4a518e195bf5e32d675b12e89736086cd7/prototypes/967-python-form-2/STRATEGY.md) gives each rule, and the learning of prototype 1 that it answers.
- [`LEARNINGS.md`](https://github.com/kalonji-tools/purba/blob/dc2cbf4a518e195bf5e32d675b12e89736086cd7/prototypes/967-python-form-2/LEARNINGS.md) answers prototype 1's five questions, says what held and what failed, and what the next design must answer.
- [`benchmark/README.md`](https://github.com/kalonji-tools/purba/blob/dc2cbf4a518e195bf5e32d675b12e89736086cd7/prototypes/967-python-form-2/benchmark/README.md) holds the port, its real output and the output of ty and pyright, every rater's scores, and the prompt they got.

### The numbers

The set-up of round 2, with the same prompt word for word. 5 is best; for both complexity rows, 5 is simplest.

| | readability | clarity | ease of use | complexity for the tester | complexity of the implementation | smallest test | fidelity | weighted, mean of 3 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| pytest, the original | 4.7 | 3.0 | 4.0 | 4.0 | 2.0 | 5.0 | reference | 4.07 |
| oxitest 4.0.0 | 3.0 | 4.7 | 3.0 | 2.7 | 2.0 | 4.3 | 5.0 | 3.72 |
| prototype 2 | 3.3 | 4.0 | 4.0 | 2.3 | 4.0 | 3.0 | 4.0 | 3.60 |

These raters scored the same pytest and oxitest files 0.28 and 0.43 lower than the raters of round 2, so a round compares only with itself.
Inside its round, prototype 1 came 2.18 below oxitest, and prototype 2 came 0.12 below it.
The smallest passing test takes 6 lines in pytest and in oxitest, 8 or 9 in prototype 2, and took 22 to 30 in prototype 1. The port is 143 lines, against 117 for the original with its fixtures and 224 for prototype 1's port.

### What held

- One named case on one line, as a typed call: ty and pyright both see a misspelled input, an input of the wrong type and a product of the wrong type.
- A refusal before the run that suggests the fix. All three raters found these more helpful than oxitest's errors.
- A failure screen that points at the case's line, with expected, reading and inputs.
- A fork for each case: with the logger reset removed, every case still passed.

### What failed

- **The tester must learn the most of the three versions:** new words such as experiment, act, assay and `handling`, and the constructs refused in an act. Complexity for the tester 2.3.
- **Code inside `except`:** `handling(ZeroDivisionError("division by zero"), …)` makes the test write the message that it then checks. All three raters lowered fidelity for it.
- **A wrong-typed input needs a bare `# type: ignore`,** which hides any other typo on its line from both checkers.
- **No fixture reaches every case,** so five acts each name the same two fixtures.

### What a third prototype must answer

- How does a case stay named and typed without oxitest's dataclass for each test?
- Where does the intent of a check live, the message that made oxitest the clearest, when purba compares each reading itself?
- How does a test check code inside `except` with the exception that the code raises, and without a `try`?
- How does a case pass a wrong-typed input on purpose without hiding other typos?
- Which words of the shape must a tester learn?
- How does a fixture reach every case of a file and stay visible?
- How does a refusal report every fault of a case at once?

Assisted-by: Claude:claude-opus-5-5
