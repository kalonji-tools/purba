## Destination

A tracked file on `main` holds purba's landscape. It states what purba is for, what surrounds it, the parts it divides into, the invariants between those parts, its cross-cutting concerns and its risks. It also ranks the parts and concerns in the order they are designed in depth.

The map is done when every section of the landscape is on `main` and the ranking names the first part or concern to design in depth.

## Notes

**Domain.** The design of purba at its highest level, built on what oxitest taught. oxitest is archived and read-only. `Yasu-umi/pytest-rs` is never cited.

**Skills every session should consult.** `/grilling` and `/domain-modeling` by default.

**This map carries execution.** Each issue lands its section of the landscape, or its record, through its own pull request. An issue the work surfaces joins this map.

### Settled at charting

- **The map ends at the landscape, and not at the design of any part.** Each part or concern is designed in depth on its own map, later and in rank order. [What do established design methods say about drawing a landscape before a deep design?](https://github.com/kalonji-tools/purba/issues/462) found that every method studied draws a short landscape before code, and that none designs everything before code.
- **The landscape has nine sections, and each one is one line or one diagram.** The sections are the problem, the quality priorities, the driver scenarios, the context, the parts and their dependencies, the invariants, the cross-cutting concerns, the risks, and the order of design. Each item takes one line, and a risk or an order line leaves the file when its design in depth merges, as [Which risks threaten purba, and in what order are its parts and concerns designed in depth?](https://github.com/kalonji-tools/purba/issues/472) decided.
- **Dependencies block, risk orders the rest, and value breaks a tie.** A part whose neighbour is undecided cannot be designed in depth yet.
- **A walking skeleton comes after this map and before the first design in depth.** It runs one trivial test through every part.
- **The eight items of [Decide the distilled feature set](https://github.com/kalonji-tools/purba/issues/10) are input, and they are not the list of parts.** Its refusals still hold.
- **The landscape is a tracked file**, because its invariants are rules an agent acts on.
- **Three premises settled before purba wrote records now become records:** the milestone and its candidate, always strict, and the empty public surface. None of them blocks a question.
- **`Landscape` and `Part` join `CONTEXT.md`** with the issue that first uses each.

### Standing preferences

- Refer to every map and issue by its **name**, never a bare number.
- Read the frontier from the `wayfinder:` labels and the native `blocked_by` edges.

## Decisions so far

<!-- one line per closed issue -->

- [What do established design methods say about drawing a landscape before a deep design?](https://github.com/kalonji-tools/purba/issues/462#issuecomment-6099871177): draw a short landscape before code, and never a complete design. Design in depth only where the risk is, and let running code check the design early. purba's landscape sits at the level of its parts, because its runtime boxes are nearly empty.
- [Which parts and cross-cutting concerns do comparable test runners have?](https://github.com/kalonji-tools/purba/issues/465#issuecomment-6100161159): pytest, cargo-nextest and unittest share eight parts. They are an entry point, discovery, a test model, selection, a protocol that runs one test, a result model, a report for a person, and interrupt handling. Fixtures by injection, hooks, a process per test, retries and state kept between runs each appear in only one or two runners, so each is a choice and not a requirement.
- [How did oxitest divide into parts, and what did each part cost?](https://github.com/kalonji-tools/purba/issues/464#issuecomment-6100239730): measured at oxitest's last commit. Its Rust held 27,894 production lines in 29 modules, and 54.5% of its Rust lines were tests. The seam was 4 functions into Rust and 202 calls back into Python, 89% of them in two files, plus a JSON line protocol to the worker processes. The pipeline and the Python fixture model drew the most fixes. Per line, the worker session and parallel execution drew the most. 16 parts sat outside the eight items of the distilled feature set, and 21 boundaries between parts moved.
- [Where does the landscape file live, and what belongs in it?](https://github.com/kalonji-tools/purba/issues/466#issuecomment-6100588595): the landscape is `/LANDSCAPE.md`, read by the stem, the architect, the coder and the reviewer. Its closing section is its register, it fits two screens, and each later question adds its own section. `Landscape` is in `CONTEXT.md`.
- [What is purba for, and which qualities rank first?](https://github.com/kalonji-tools/purba/issues/467): a tester needs a run that tells the truth, pytest is held by backward compatibility, and a run can go green while it checks nothing. The qualities rank honest outcome, explicit, legible result, reviewable core, fast feedback, each with one Given/When/Then scenario in `LANDSCAPE.md`. [purba ranks an honest outcome first](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-ranks-an-honest-outcome-first.md) holds why.
- [What does each way of hosting CPython give a Python test runner written in Rust, and what does it cost?](https://github.com/kalonji-tools/purba/issues/481#issuecomment-6107174085): the arrangements differ in which interpreter runs the tester's code. An extension module runs inside the tester's own CPython. A Rust host that loads the tester's `libpython` must find a shared library of the exact minor version, and joins a virtual environment only through its executable's path. A Rust host that ships its own CPython loads a compiled package only when its version and threading variant match. Only a host reads tests before an interpreter exists, and neither test runner read ships a host.
- [Which way of hosting CPython holds up when purba runs one test in a tester's virtual environment?](https://github.com/kalonji-tools/purba/issues/482): purba stays an extension module that the tester's interpreter loads, so CPython is outside its boundary. A Rust host ran the test on the right interpreter only with a launcher and the venv first on `PATH`; otherwise it ran elsewhere, and once it reported an interpreter that did not run the test.
- [What surrounds purba, and where is its boundary?](https://github.com/kalonji-tools/purba/issues/468): purba runs inside the tester's interpreter as an extension module, so CPython is outside its boundary. Its neighbours are the tester, the integrator, the tester's project and CPython; `conftest.py`, pytest, the packager and any plugin stay outside. The plugin author is now the library author. [purba runs inside the tester's interpreter](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-runs-inside-the-testers-interpreter.md) holds why.
- [Which parts does purba divide into, and which part depends on which?](https://github.com/kalonji-tools/purba/issues/469): purba divides by responsibility, and not by language, into command, selection, parsing, dispatch, execution, fixtures, assertion and reporting. Parsing and fixtures depend on no other part, and command depends on three. The Rust/Python seam, strictness, configuration and interrupt handling are concerns, and async is a property of execution. [purba divides by responsibility and not by language](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md) holds why.
- [Which cross-cutting concerns does purba carry?](https://github.com/kalonji-tools/purba/issues/470): purba carries the Rust/Python seam, strictness, configuration, interrupt handling and errors. A concern is what two or more parts follow, what no part can own, and what is designed in depth on its own; `Concern` is in `CONTEXT.md`. Output capture and the timeout of a test belong inside a part, and lazy work is an invariant. [A concern is what no part can own](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-concern-is-what-no-part-can-own.md) holds why.
- [Which invariants hold between purba's parts?](https://github.com/kalonji-tools/purba/issues/471): eight invariants, each an absence that two or more parts follow: lazy work, an outcome is data, an outcome is final, one identity, one parser, an async fixture stays on its loop, an async fixture shares its test's task, and the diagram is the only wiring. An invariant needs no design of its own, which separates it from a concern; `Invariant` is in `CONTEXT.md`. [An invariant needs no design of its own](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-invariant-needs-no-design-of-its-own.md) holds why.
- [Which risks threaten purba, and in what order are its parts and concerns designed in depth?](https://github.com/kalonji-tools/purba/issues/472): nine risks, each a failure a test can check that lands on one part or concern. A risk scores its probability times the impact of the quality it breaks; `Risk` is in `CONTEXT.md`. A design in depth waits for every part it uses and every concern that crosses it, and risk orders the rest. The order starts with errors and ends with command. A risk or order line leaves the landscape when its design merges. [A design in depth waits for what it assumes](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-design-in-depth-waits-for-what-it-assumes.md) holds why.

## Not yet specified

- **Where an issue of a milestone merges, how a milestone reaches `main`, and what protects the milestone's branch.** [Decide the comprehension gates and branching model](https://github.com/kalonji-tools/purba/issues/8) put each issue on a milestone branch and rebased that branch onto `main`. The ruleset that protects `main` names no other branch, and review happens where an issue merges. No milestone branch has existed yet, so the first milestone decides it.

## Out of scope

- **Each design in depth of a part or concern.** This includes [Decide the Rust/Python placement rule](https://github.com/kalonji-tools/purba/issues/6), [Design the candidate-runner harness](https://github.com/kalonji-tools/purba/issues/17), [Design the upstream-coverage mark and how it enforces](https://github.com/kalonji-tools/purba/issues/18) and [Design the architecture: crate topology, module layout, pipeline shape, and seam direction](https://github.com/kalonji-tools/purba/issues/29). Each one is its own map, in the order the landscape ranks.
- **The walking skeleton.** It is the next map.
- **The checks that strictness allows.** They are designed with the part that runs them.
- **The tool that teaches in a tutorial, and the public docs site.** They wait until the project docs are clear.
- **A plugin API and any release**, with [Write the runtime defect template](https://github.com/kalonji-tools/purba/issues/130) and [Write the template for proposing work purba does not do yet](https://github.com/kalonji-tools/purba/issues/131).

Assisted-by: Claude:claude-opus-5-5












