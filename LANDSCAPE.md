# purba's landscape

This file shows purba whole, at the level of its parts, and ranks the order in which each part and concern is designed in depth.

## The problem

A [tester](CONTEXT.md#tester) needs a test run to tell the truth about their code, fast enough to run often.
pytest is the most used Python test framework, at about twice the share of unittest.
Its core is held by the backward compatibility its users depend on, so its strict options stay off by default, and a change like subtests took nine years to land.
Its collection is import, so selecting ten tests still imports the whole suite.
The language lets a test do almost anything, and agents that write tests have been measured editing the test instead of fixing the code.
So a run can go green while checking nothing, and the reader may not notice.

## The quality priorities

Each quality wins over every quality below it.

1. **Honest outcome.** Green means a behaviour was checked, `unknown` is never shown as clean, and no outcome depends on the cases that ran beside the test.
2. **Explicit.** Nothing affects a test, or its outcome, unless the test or its case names it, and a test, or each of its cases, names each input.
3. **Legible result.** A person and an agent both read what failed and why, with no re-run.
4. **Reviewable core.** A change inside one part can be reviewed without reading another part.
5. **Fast feedback.** Selecting a subset does no work for the tests outside it.

## The driver scenarios

Each quality has one scenario, and a test can check it on any machine.

- **Honest outcome.** Given a pinned third-party suite and its desired-state suite, when pytest runs the first and purba the second, then each test name has the same outcome in both.
- **Explicit.** Given a test that checks nothing, when purba runs it, then purba does not report it as passed.
- **Legible result.** Given the deliberately broken pinned suite, when purba runs it, then each failure's report matches its agreed expected output, as text for a person and as data for an agent.
- **Reviewable core.** Given a change inside one part that leaves its interface unchanged, when the change is made, then no file of another part changes.
- **Fast feedback.** Given a 10,000-test suite, when the tester selects 10 tests, then no other test module is imported.

[purba ranks an honest outcome first](docs/decisions/purba-ranks-an-honest-outcome-first.md) holds why for these three sections.

## The context

```mermaid
flowchart LR
  tester["tester<br/>(a person or an agent)"]
  integrator["integrator<br/>(CI, an IDE)"]
  project["the tester's project<br/>(tests and code under test)"]
  cpython["CPython<br/>(the tester's interpreter)"]
  purba(["purba"])
  tester -- "runs" --> purba
  purba -- "a report, as text and as data" --> tester
  integrator -- "runs" --> purba
  purba -- "an exit code and data" --> integrator
  cpython -- "loads, as an extension module" --> purba
  purba -- "reads the tests as text, then imports the selected ones" --> project
```

[purba runs inside the tester's interpreter](docs/decisions/purba-runs-inside-the-testers-interpreter.md) holds why.

## The parts and their dependencies

- **command.** Reads the arguments, lends each parsed module to selection and each selected one to assertion, starts a run, and returns reporting's exit code.
- **selection.** Reads the AST of each test file, imports none of them, answers which tests a query names, and refuses each test that purba cannot call. [purba picks a test by its name, and the tests of a run by one query](docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md#decision-outcome) holds its design in depth.
- **query.** Turns the text of a query into a tree of terms, and expands each alias. It writes the text of a query from a list of ids. It refuses a query that nests too deep or does not parse, and an alias that names itself. [purba picks a test by its name, and the tests of a run by one query](docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md#decision-outcome) holds its design in depth.
- **parsing.** Reads a test file, turns its source into an AST, and reports a file that does not parse as a project error. It holds what selection and assertion share: the facts of each module and of each test, the asserts at the end of a test, the blocks of a statement, where each name of a test comes from, and each assert's shape. [Wayfinder: purba's parsing, reading each module that CPython runs](https://github.com/kalonji-tools/purba/issues/1126) holds its design in depth.
- **execution.** Runs the modules of a run through one call, and hands on each test's outcome, or the error it gave in place of one. It forks a zygote that imports each module once, and that forks a process for each test. In that process, it builds through fixtures each input that `use(…)` names, calls the test, and sends the facts of its case. purba's process decides the outcome from them. For a module that stops before its tests, execution hands on the module once, with its error, each thread's error and its tests. For a load that the first interrupt lands in, execution hands on no project error of the load. After each load and each test, execution hands on the error of each thread that the zygote or the test's process took.
- **fixtures.** Builds each input that `use(…)` names, in a test or in each of its cases. After each case, it undoes each stock and checks each `restore`. [Wayfinder: fixtures, the part that builds each input a test names](https://github.com/kalonji-tools/purba/issues/1435) holds its design in depth.
- **kit.** Holds each piece that a test imports from purba: its name, and the object that a test calls. [The Rust/Python seam is a kit of pieces that a test imports and that fit together](docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#decision-outcome) holds its design in depth.
- **assertion.** Rewrites each assert in a selected module before the run, except a tuple assert, so that a failure shows its values, and loads the module when execution imports it. [Wayfinder: assertion, the part that rewrites each assert so that a failure shows its values](https://github.com/kalonji-tools/purba/issues/1608) holds its design in depth.
- **reporting.** Renders each outcome as text for a person, and as data for an agent or an integrator.

In the parts diagram, an arrow points from a part to the part whose interface it uses.

```mermaid
flowchart TD
  command -- "a query, and what each selected test carries" --> selection
  command -- "the outcomes" --> reporting
  command -- "a module" --> parsing
  command -- "a rewrite" --> assertion
  command -- "each module with its selected tests, each test's outcome, and whether an interrupt was kept" --> execution
  selection -- "an AST" --> parsing
  selection -- "the text of a query, and the aliases" --> query
  selection -- "the name of each piece, and of its module" --> kit
  assertion -- "an AST" --> parsing
  assertion -- "the piece that a class is, and an approx, for its number and the words of a gap" --> kit
  execution -- "the inputs a test names" --> fixtures
  execution -- "a rewritten module" --> assertion
  execution -- "a test, for the reason that skip_if set on it, an exception, for what purba prints of it, and the warning filters, for whether a warns set them" --> kit
  fixtures -- "a default, for the fixture that use() names, a case(), for its values, a stock, for its base, its faults and the name of each method, an exception, for what purba prints of it, and a class, for its name" --> kit
```

```mermaid
sequenceDiagram
  actor tester
  participant main as _main
  participant command
  participant parsing
  participant selection
  participant assertion
  participant execution
  participant fixtures
  participant reporting
  tester ->> main: purba test_a.py
  main ->> command: the arguments
  command ->> parsing: the path test_a.py
  Note over parsing: the only read of test_a.py
  parsing -->> command: the parsed module
  command ->> selection: the path, and the parse it lends
  selection -->> command: three selected tests, and none that it refuses
  command ->> assertion: the parse it lends
  assertion -->> command: its rewrite
  loop each test that selection refuses
    command ->> reporting: the test, and why selection refuses it
    reporting ->> tester: its line
  end
  command ->> execution: test_a.py once, with its rewrite and its three tests
  Note over execution: forks a zygote that loads test_a.py
  execution ->> assertion: its rewrite
  assertion -->> execution: the loaded module
  loop each selected test
    Note over execution: the zygote forks the test's process
    execution ->> fixtures: the inputs the test names
    fixtures -->> execution: no inputs
    Note over execution: calls the test in Python
    execution -->> command: the test, and its outcome
    command ->> reporting: the test, and its outcome
    reporting ->> tester: its line
  end
  Note over command: writes the failures to .purba/failed.q
  command ->> reporting: the end of the run
  reporting ->> tester: the count, the line that names .purba/failed.q, then the line that says what the seed repeats
  reporting -->> command: exit code 1
  command -->> main: exit code 1
  main -->> tester: the process exits 1
```

[purba divides by responsibility and not by language](docs/decisions/purba-divides-by-responsibility-and-not-by-language.md) holds why.
[Command lends one parse to selection and assertion](docs/decisions/command-lends-one-parse-to-selection-and-assertion.md) holds why command hands each parsed module on.
[A worker loads each module once, and command hands each module once](docs/decisions/a-worker-loads-each-module-once.md) holds why command hands execution each module once, and why a worker loads it once.
[Execution runs the modules of a run through one call, from what command builds for each test](docs/decisions/execution-runs-the-modules-of-a-run.md) holds why no other part runs the modules, and why command builds what each test carries.
[Parsing walks a test's ending asserts and a body's blocks once, for selection and assertion](https://github.com/kalonji-tools/purba/issues/1102), [Parsing names the form of each expectation once, for selection and assertion](https://github.com/kalonji-tools/purba/issues/1103) and [Parsing matches the shape of each expectation in Rust, on ruff's AST](docs/decisions/parsing-matches-the-shape-of-each-expectation-in-rust-on-ruffs-ast.md) hold why parsing holds what selection and assertion share.
[Execution calls a test by its function's name, and reporting prints the identity it is given](docs/decisions/execution-calls-a-test-by-its-functions-name.md) holds why execution and reporting never name the identity's type.
[Reporting renders the exit code, and command returns it](docs/decisions/reporting-renders-the-exit-code-and-command-returns-it.md) says which part holds the rule that counts, and which part renders the exit code.

## The invariants

- **lazy work.** No part imports, rewrites, builds or runs anything outside the selection, in command, execution, fixtures and assertion.
- **an outcome is data.** An outcome, an error, a warning and a tally carry no live Python object, in execution and reporting.
- **an outcome is final.** No part changes an outcome once it is made, in execution and reporting.
- **one identity.** No part names a test except by the identity that selection gives it, in execution and reporting.
- **one parser.** No part but parsing turns Python source into an AST, in selection and assertion.
- **an async fixture stays on its loop.** No async fixture leaves the event loop that built it, in execution and fixtures.
- **an async fixture shares its test's task.** No async fixture built for one test runs outside that test's task, in execution and fixtures.
- **the diagram is the only wiring.** No part uses an interface that the parts diagram does not draw, in every part.

[An invariant needs no design of its own](docs/decisions/an-invariant-needs-no-design-of-its-own.md) holds why.

## The cross-cutting concerns

- **the Rust/Python seam.** Carries a live Python object between Rust and Python, in parsing, execution, fixtures, kit and assertion. [The Rust/Python seam is a kit of pieces that a test imports and that fit together](docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#decision-outcome) holds its design in depth.
- **strictness.** Refuses a test that breaks a practice of testing, and shows each departure as a suppression with its reason, in command, selection, execution, fixtures, assertion and reporting. No switch turns it off. [purba is always strict](docs/decisions/purba-is-always-strict.md#decision-outcome) holds its design in depth.
- **configuration.** States facts about the project, tightens a check, or changes behaviour that no check reads, in command, selection, execution, assertion and reporting. No value loosens a check, except the count of cases at once. Its crate is `purba-config`. [purba reads configuration from six levels, and the higher level overwrites the lower](docs/decisions/purba-reads-configuration-from-six-levels.md#decision-outcome) holds its design in depth.
- **interrupt handling.** Stops the run on an interrupt and tears down what was built, in command, execution, fixtures and reporting. [An interrupt stops the run, and a second one exits at once](docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome) holds its design in depth.
- **errors.** Keeps a test's outcome, an invocation error, a project error and an internal error apart, and finds the name nearest to an unknown word, in every part. Its crate is `purba-errors`. [A failure's kind is what the part that first sees it observes](docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) holds its design in depth.

[A concern is what no part can own](docs/decisions/a-concern-is-what-no-part-can-own.md) holds why.

## The risks

Each [risk](CONTEXT.md#risk) lands on the one part or concern whose design in depth reduces it.

- **an outcome depends on the worker.** Given a selection, when it runs on one worker and then on many, then the outcome of some test differs. Lands on execution; probability high, impact high.
- **an async fixture leaves its loop or its task.** Given an async test that names an async fixture, when its case runs, then the fixture's value sits on a loop or a task other than the test's. Lands on execution; probability medium, impact high.
- **a test imports another directory's module of the same name.** Given two test directories that each hold `helper.py`, when both run, then a test reads the other directory's `helper`, and its outcome depends on which test ran first. Lands on execution; probability medium, impact high.
- **a change in one part edits another part.** Given a change inside one part that leaves its interface unchanged, when the change is made, then a file of another part changes. Lands on command; probability high, impact medium.

## The order of design

Each part or concern waits for the parts it uses and the concerns that cross it, and risk orders what nothing blocks.

1. **execution.**
2. **reporting.**
3. **command.**

[A design in depth waits for what it assumes](docs/decisions/a-design-in-depth-waits-for-what-it-assumes.md) holds why for these two sections.

## What belongs in this file

This section is the register of this file, and [a register belongs to one location](docs/decisions/a-register-belongs-to-one-location.md#confirmation) names it.

The file holds nine sections, in this order: the problem, the quality priorities, the driver scenarios, the context, the parts and their dependencies, the invariants, the cross-cutting concerns, the risks, and the order of design.

A line belongs here when all three are true.

1. It is one line or one diagram under one of the nine sections.
2. It states purba's shape now, or it links the record or issue that holds why for the lines above it. A line of a part or a concern links only its design in depth, because the order of design reads any link there as that design.
3. It defines no word. A word specific to purba goes in `CONTEXT.md`.

A diagram is a `mermaid` fence, as [a figure in a record is a fence GitHub renders](docs/decisions/a-figure-in-a-record-is-a-fence-github-renders.md) requires of a record.

Each item takes one line.
A risk or an order line leaves the file when the design in depth of its part or concern merges.
