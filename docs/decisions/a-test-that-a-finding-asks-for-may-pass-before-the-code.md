# A test that a finding asks for may pass before the code, when the change keeps what it checks, and then fails under a mutant

## Context and Problem Statement

A finding of the test critique can name a behaviour that the change keeps, and that no test checks.
The test of that behaviour passes on the code before the change, because that code already holds the behaviour.
The critique record asks each test that a finding asks for to fail before the code follows.
So no rule allowed that test, and a post pass held it only through a judgement.

A test that passes on the code before the change can also pass where the behaviour breaks.
No critique reads a test that a finding asks for before the code follows.

| fact | source |
|---|---|
| a test that a finding asks for fails before the code follows, and its probe shows it fail | a test critique reads a change's tests before its code is pushed, [L35](https://github.com/kalonji-tools/purba/blob/f2b0ebc0/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L35) and [L94-L95](https://github.com/kalonji-tools/purba/blob/f2b0ebc0/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L94-L95) |
| a characterization test passes only in the first push, and the critique reads it | [the same record, L78-L82](https://github.com/kalonji-tools/purba/blob/f2b0ebc0/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L78-L82) |
| a later push owes a critique only for a test that nobody asked for | [the same record, L98-L99](https://github.com/kalonji-tools/purba/blob/f2b0ebc0/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L98-L99) |
| a critique runs no tool, and each critique costs a context | the same record, [L50](https://github.com/kalonji-tools/purba/blob/f2b0ebc0/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L50) and [L106](https://github.com/kalonji-tools/purba/blob/f2b0ebc0/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L106) |
| the author sees each test fail first, except in a change with no new behaviour | [an implementation follows test-driven development, L47-L64](https://github.com/kalonji-tools/purba/blob/f2b0ebc0/docs/decisions/an-implementation-follows-test-driven-development.md?plain=1#L47-L64) |
| the test of finding 2 of a refactor passed on the code before the change, and post pass 1 held it only through its judgement 3 | [pull-1593.md L17, L34](../evidence/a-test-that-a-finding-asks-for-may-pass-before-the-code/nearest-alias-review/pull-1593.md): [issuecomment-7783017002.md L16-L17, L21](../evidence/a-test-that-a-finding-asks-for-may-pass-before-the-code/nearest-alias-review/issuecomment-7783017002.md), [issuecomment-7783395371.md L103, L105, L109](../evidence/a-test-that-a-finding-asks-for-may-pass-before-the-code/nearest-alias-review/issuecomment-7783395371.md) |
| that test fails under a mutant of the kept behaviour, on the code before the change | [issuecomment-7787553743.md L58, L65, L69, L116-L126](../evidence/a-test-that-a-finding-asks-for-may-pass-before-the-code/finding-test-spec/issuecomment-7787553743.md) |
| `contains("fsat names no test")` holds on the line of the code before the change, and on the line of that mutant | the same probe |
| mutation testing judges a set of test data by the mutants that it tells apart from the program | [DeMillo, Lipton and Sayward, "Hints on Test Data Selection: Help for the Practicing Programmer", 1978](https://ieeexplore.ieee.org/document/1646911/) |

## Considered Options

- **Each test that a finding asks for fails first.** A finding of a kept behaviour then gets no test, and goes under "What you must decide".
- **The test goes in with the code.** No run on the code before the change shows that the change keeps the behaviour.
- **The pass alone.** A test that checks too little passes too: `contains("fsat names no test")` holds on both lines of the probe.
- **A new critique reads the test.** It costs a context. A critique runs no tool.

## Decision Outcome

**Reach:** [implementation plan](../../CONTEXT.md#implementation-plan) [pull request](../../CONTEXT.md#pull-request) `crates/**` `tests/**` `scripts/**` `/AGENTS.md`

**Area:** workflow

**A test that a finding of the [test critique](../../CONTEXT.md#test-critique) asks for may pass before the code, when the change keeps what it checks.**
Its pass on the code before the change shows the behaviour that the change must keep.
A pass alone shows no check, so a mutant shows that the test fails where the behaviour breaks.

- **The row:** its row in the test list says that it passes today, and names the behaviour that the change keeps.
- **The push:** it goes in a push of the tests alone, before the code, as [a test critique reads a change's tests before its code is pushed](a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md#decision-outcome) asks.
- **The mutant:** its [probe](../../CONTEXT.md#probe) also shows it fail under a mutant of that behaviour, on the code before the change. The probe holds the diff of the mutant and the failed run. Nobody pushes the mutant.
- **A mutant that the critique ran does not count.** The test did not exist then.

purba departs from mutation testing, and asks one mutant for one test, because the mutant proves only that this test checks the kept behaviour.

**Downside:**

- **The author picks the mutant.** A mutant of another behaviour proves only that the test checks that one. Whether the mutant breaks the kept behaviour is a judgement.
- **A characterization test of the first push still shows no mutant.** Only the critique reads it, and a critique runs no tool.
- **Whether a change keeps a behaviour is a judgement.** The author decides it, and the reviewer reads it.
- **The mutant costs a build of the code before the change.** No change measured that cost.

## Confirmation

No command checks this rule.
The reviewer reads the probe of each test that a finding asks for.

[A test critique reads a change's tests before its code is pushed](a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md#decision-outcome) asks each other test that a finding asks for to fail first.
[An implementation follows test-driven development](an-implementation-follows-test-driven-development.md#decision-outcome) asks each test of a new behaviour to fail first.

[May a test that answers a finding of the test critique pass before the code?](https://github.com/kalonji-tools/purba/issues/1594) decided the rule.

## Evidence

- **[nearest-alias-review](../evidence/a-test-that-a-finding-asks-for-may-pass-before-the-code/nearest-alias-review/).** The body of the agent's pull request [refactor: let query alone find the nearest alias](https://github.com/kalonji-tools/purba/pull/1593), its probe, and its post pass 1, as they read on 2026-12-16. The body ties finding 2 of the test critique to the test of a platform's bare word. The probe runs the tests of step 3 on the code before the change, at `584644c2`. The post pass reads `4d397d63`, and holds some checks only through a judgement.
- **[finding-test-spec](../evidence/a-test-that-a-finding-asks-for-may-pass-before-the-code/finding-test-spec/).** The agent's spec on [May a test that answers a finding of the test critique pass before the code?](https://github.com/kalonji-tools/purba/issues/1594), as it read on 2026-12-16. It reads `main` at `f2b0ebc0`. Its probe 1 runs the test of a platform's bare word under a mutant of the kept line, at `584644c2`.
