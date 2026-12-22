## Resolved

While the red run of a change waits, a context that did not write the tests reads them.
It reads the spec, the test list of the implementation plan, the tests in every layer that can see the behaviour, the red run's log, and the records that `mise run list:records` names on the head of the tests.
No tool runs while the red run waits, because the code under test is not written yet.

### 1. What it judges

| judgement | measured against |
|---|---|
| a missing case | the cases of the spec, each Confirmation line of a record it reads, and the edge cases it names itself: empty, one, many, an error, a boundary. It labels each edge case a judgement. |
| a repeat | another test in the same layer with the same input and the same check. A test in another layer that checks the same rule is not a repeat. |
| a wrong layer | the layer rule of a record, where one holds. Where none does, it labels its finding a judgement. |
| a wrong reason | the reason that the test list states, in meaning, not in its text. A build error counts only when the test list names it. Each other case of that crate is then unproven. |

It also judges each test against four practices from [the survey of testing practices](https://github.com/kalonji-tools/purba/blob/bbc590c8ad4667f9880166b9d73ef6a6e46fbae4/research/testing-practices.md#answer): the test decides its own verdict (P1), gives the same result on the same code (P2), and does not depend on another test (P3), and no test is switched off (P14).
The survey gives P1 to P3 the strongest evidence, and disputes P14 only for a skip that states its reason.
The sources contradict each other on P4 to P13, so it does not judge those.

### 2. The layers

purba tests in five layers: Rust unit tests, the tests under `crates/*/tests`, the `bats` tests of its scripts, the tests inside a cargo script, and the end-to-end tests on the wheel.
It reads every layer that can see the behaviour, not only the layers the change touches.

Three records state a layer rule today:

| part | rule | source |
|---|---|---|
| cargo script | the tests of what it reads go inside it, and its refusals go to `bats` | [an implementation follows test-driven development L35](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/docs/decisions/an-implementation-follows-test-driven-development.md?plain=1#L35) |
| command | a rule fails the tests of the part that owns it | [a command test checks only command's rules L26](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/docs/decisions/a-command-test-checks-only-commands-rules.md?plain=1#L26) |
| wheel | the test crosses the console script and the wheel | [bats tests the installed wheel from outside purba L29](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md?plain=1#L29) |

No record says which tests are Rust unit tests and which go under `crates/*/tests`.

### 3. Where the rule lives

- **A new record,** in the area `workflow`. Draft title: "a context that did not write the tests reads them while their red run waits". [`AGENTS.md` L58](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/AGENTS.md?plain=1#L58) asks for a new record, and the title of [an implementation follows test-driven development](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/docs/decisions/an-implementation-follows-test-driven-development.md) does not say what is judged.
- **The steps go in a file under `docs/agents/`,** in the way [`post-pass.md`](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/docs/agents/post-pass.md) holds the post pass's steps. Its filename waits for the name of the review.
- **One line goes in `AGENTS.md`,** under "When you open a pull request", after [L30](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/AGENTS.md?plain=1#L30): "While the red run waits, have a context that did not write the tests read them against the spec, the test list and the red log, and post what it finds."
- **`CONTEXT.md` gains the term Layer:** the five places above where a test of purba runs.

The record writes "a context that did not write the tests", never "reader": [Reader](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/CONTEXT.md?plain=1#L231) is an actor.
It writes "job", never "lane": a [Lane](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/CONTEXT.md?plain=1#L139) is a set of lints that `Quality` runs.
It writes "test" and "test list" as the TDD record does.

### Facts this answer rests on

| fact | source |
|---|---|
| the author pushes the test alone, and the code follows | [an implementation follows test-driven development L47](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/docs/decisions/an-implementation-follows-test-driven-development.md?plain=1#L47) |
| cargo-mutants `--in-diff` runs no mutant for a diff that changes only test code | [in-diff.md L22](https://github.com/sourcefrog/cargo-mutants/blob/8ab1dc786a1f61a4e370416cc6c68b81a704e917/book/src/in-diff.md#L22) |
| a mutant of `whence.rs` that `cargo test` missed, wheel test 60 caught | [`research/test-review-tools.md` § 5](https://github.com/kalonji-tools/purba/blob/e4cc37cf0ca827df468f9ecc295627bce94a3ee8/research/test-review-tools.md#a-mutant-missed-by-cargo-test-caught-by-the-wheel) |
| two tests that reach the same lines can check different inputs | [the same file, § 3](https://github.com/kalonji-tools/purba/blob/e4cc37cf0ca827df468f9ecc295627bce94a3ee8/research/test-review-tools.md#the-probes-on-purba) |
| the case "an `any()` that holds stops at its first true item" joined the test list only in the fold of the third post pass | [the body of PR #1047](https://github.com/kalonji-tools/purba/pull/1047), step 11 of the implementation plan |
| the post pass runs its judging steps in a context that did not write the change | [`post-pass.md` L12](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/docs/agents/post-pass.md?plain=1#L12) |
| `mise run list:records` prints the records that a change names | [`post-pass.md` L8](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/docs/agents/post-pass.md?plain=1#L8) |

### Rejected

- **Only the missing case and the wrong reason.** A repeat and a wrong layer go unread.
- **Only the layers the change touches.** A gap that another layer closes reads as a gap.
- **Every practice from P1 to P14.** The sources contradict each other on P4 to P13.
- **Only purba's records.** A flaky test and a skipped test go unjudged.
- **Coverage of the old code while the red run waits.** The new code is absent.
- **Cases from the spec alone, or the spec and the Confirmation lines.** An edge case that neither states reaches the test list only after the code, as the first true item of an `any()` did in PR #1047. That is a judgement.
- **A repeat across layers.** It flags a wheel test that a record asks for.
- **"A rule fails the tests of the part that owns it", widened to every crate.** It is a new rule, and this issue did not weigh it.
- **The exact text of the reason.** The test list is prose.
- **Every record about testing.** Most do not reach the change.
- **One more section of the TDD record.** Its title does not answer this question.
- **The steps inside the record.** The record grows past its point.

### Not decided here

- What the review posts, and whether the code waits for it, goes to a new issue.
- What the review is called goes to a new issue that waits for that one.
- Whether a mutation run follows once the code lands stays in the map's "Not yet specified".

Assisted-by: Claude:claude-opus-5-5
