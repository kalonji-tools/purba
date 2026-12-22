## Spec, read against `main` at `f2b0ebc0`

### The answer

**Yes. A new record, "A test that a finding asks for may pass before the code, when the change keeps what it checks, and then fails under a mutant", holds the answer.** No title on `main` answers the question (A1), so the answer goes in a new record (A2).

> [Post pass 1 of #1596, C5](https://github.com/kalonji-tools/purba/pull/1596#issuecomment-7788273171): whether a title on `main` answers the question is a judgement, and A1 states it as a fact.

| file | change |
|---|---|
| new: `docs/decisions/a-test-that-a-finding-asks-for-may-pass-before-the-code.md` | the record |
| `a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md` L35 | "then fails before the code follows" becomes "then runs on the code before the change", because a test of a kept behaviour passes there (A3) |
| `a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md` L95 | "Its probe shows it fail before the code follows" gains "or pass, and fail under a mutant". The line links the new record (A2, A3) |
| `an-implementation-follows-test-driven-development.md`, after L64 | one line: a test that a finding asks for may pass in a change that adds behaviour too, and links the new record. L47 asks every test to fail first, and L60-L64 excuse only a change with no new behaviour (A4) |
| `AGENTS.md`, after L33 | one line carries the rule to an agent, and links the new record |
| `docs/README.md` | the new record, under "The pull-request workflow" |

The draft of the Decision Outcome. The person owns it.

```
Reach: implementation plan, pull request, crates/** tests/** scripts/** /AGENTS.md
Area: workflow

A test that a finding of the test critique asks for may pass on the code before the
change, when the change keeps the behaviour that it checks.

- Its row in the test list says that it passes today, and names the behaviour that
  the change keeps.
- It goes in a push of the tests alone, before the code. Its run on the code before
  the change shows the behaviour that the change must keep.
- Its probe also shows it fail under a mutant of that behaviour, on the code before
  the change. The probe holds the diff of the mutant and the failed run. Nobody
  pushes the mutant.
- A run of the critique does not count, because the test did not exist then.
- A test that a finding asks for, and that fails before the code, follows the
  critique record unchanged.

Downside:
- The author picks the mutant. A mutant of another behaviour proves only that the
  test checks that one. Whether it breaks the kept behaviour is a judgement.
- A characterization test of the first push shows no mutant, because the critique
  reads it. A later push owes no critique, so the mutant takes its place.
- Whether a change keeps a behaviour is a judgement.
- The mutant costs a build of the code before the change. No change measured it.
```

Considered Options: the four that round 1 of this question weighed beside the pick. Each is one line, with its means.

> [Post pass 1 of #1596, C6](https://github.com/kalonji-tools/purba/pull/1596#issuecomment-7788273171): round 1 ran in the session, so that it weighed these four is unmeasured.

- **No test passes before the code, as on `main`.** A finding of a kept behaviour gets no test, and goes under "What you must decide".
- **The test goes in with the code.** No run on the code before the change shows that the change keeps the behaviour.
- **The pass alone.** A test that checks too little passes too: `contains("fsat names no test")` holds on both lines of probe 1.
- **A new critique reads the test.** It costs a context, and a critique runs no tool (A3).

Confirmation: "No command checks this rule. The reviewer reads the probe of each test that a finding asks for." Then one line links the critique record, and one links the TDD record (A2).

| # | claim | evidence |
|---|---|---|
| A1 | The titles nearest the question answer other questions: when the critique reads the tests, and that an implementation follows TDD. | [`docs/README.md`, L173-L192](https://github.com/kalonji-tools/purba/blob/f2b0ebc0/docs/README.md?plain=1#L173-L192) |
| A2 | The answer to a new question goes in a new record. The new record and the older one link each other, each in one line. | [`AGENTS.md`, L61](https://github.com/kalonji-tools/purba/blob/f2b0ebc0/AGENTS.md?plain=1#L61), [the record of a new question, L46-L47](https://github.com/kalonji-tools/purba/blob/f2b0ebc0/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L46-L47) |
| A3 | The critique record says that a test for a finding fails before the code (L35), and that its probe shows it fail (L94-L95). It lets a characterization test pass only in the first push (L78-L82). A later push owes a critique only for a test that nobody asked for (L98-L99). A critique runs no tool (L50). | [the critique record](https://github.com/kalonji-tools/purba/blob/f2b0ebc0/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L35-L99) |
| A4 | The TDD record asks the author to see the test fail before the code (L47-L48). It lets a characterization test pass only in a change with no new behaviour (L60-L64). | [the TDD record](https://github.com/kalonji-tools/purba/blob/f2b0ebc0/docs/decisions/an-implementation-follows-test-driven-development.md?plain=1#L47-L64) |
| A5 | In [the pull request of #1588](https://github.com/kalonji-tools/purba/pull/1593), finding 2 named a kept line with no test. Its test passed on the code before the change, and post pass 1 held that only through judgement 3. | [critique, finding 2](https://github.com/kalonji-tools/purba/pull/1593#issuecomment-7782972555), [probe at `584644c2`](https://github.com/kalonji-tools/purba/pull/1593#issuecomment-7783017002), [post pass 1](https://github.com/kalonji-tools/purba/pull/1593#issuecomment-7783395371) |
| A6 | That test fails under a mutant of the kept line, on the code before the change. | probe 1 below |

<details><summary>Probe 1: the test of finding 2, on the code before the change, then under a mutant</summary>

The head is [`584644c2`](https://github.com/kalonji-tools/purba/commit/584644c2297383c7d51e1538ddb27c56a8024fe0), the push of the tests that answer the findings. The mutant hands the platform's query the project's aliases, as the mutant `platform` of the critique's probe B does.

```console
$ git rev-parse --short HEAD
584644c2
$ git diff --stat
$ LD_LIBRARY_PATH=<python LIBDIR> mise exec -- cargo test -p purba-selection --test platform a_bare_word_of_a_platform
test a_bare_word_of_a_platform_names_no_alias_of_the_project ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out; finished in 0.00s
```

```diff
diff --git a/crates/selection/src/query.rs b/crates/selection/src/query.rs
index 895936c9..ec136691 100644
--- a/crates/selection/src/query.rs
+++ b/crates/selection/src/query.rs
@@ -677,7 +677,10 @@ pub fn reach(root: &Path, query: Option<&Query>, dials: &Dials) -> Result<Reache
         .map_err(Stop::Query)?;
     let mut reached = stage_one_for(root, query.as_ref(), patterns, tags).map_err(Stop::Unnamed)?;
     reached.left = reached
-        .leave_out(root, patterns, platform)
+        .leave_out(root, patterns, platform, &query.as_ref().map_or_else(
+            || aliases.names().into_iter().zip(aliases.forms()).map(|(n, f)| (n.to_owned(), f.to_owned())).collect(),
+            |q| q.aliases.clone(),
+        ))
         .map_err(Stop::Platform)?;
     Ok(reached)
 }
@@ -962,13 +965,14 @@ impl Reached {
         root: &Path,
         patterns: &Patterns,
         platform: &Platform,
+        aliases: &[(String, String)],
     ) -> Result<Option<(&'static str, usize)>, Vec<String>> {
         let mut errors = Vec::new();
         let mut left = None;
         for &(system, ref tree) in &platform.queries {
             let unnamed =
                 |unnamed: Unnamed| format!("{system} under [tool.purba.platform]: {unnamed}");
-            let term = match Term::of(tree, root, patterns, &self.found, &[], &Tags::default()) {
+            let term = match Term::of(tree, root, patterns, &self.found, aliases, &Tags::default()) {
                 Ok(term) => term,
                 Err(refusal) => {
                     errors.push(unnamed(refusal));
```

```console
$ git rev-parse --short HEAD
584644c2
$ git diff --stat
 crates/selection/src/query.rs | 8 ++++++--
 1 file changed, 6 insertions(+), 2 deletions(-)
$ LD_LIBRARY_PATH=<python LIBDIR> mise exec -- cargo test -p purba-selection --test platform a_bare_word_of_a_platform
test a_bare_word_of_a_platform_names_no_alias_of_the_project ... FAILED
thread 'a_bare_word_of_a_platform_names_no_alias_of_the_project' (3305907) panicked at crates/selection/tests/platform.rs:190:5:
  left: Some(Platform(["linux under [tool.purba.platform]: fsat names no test or alias; the nearest alias is fast"]))
 right: Some(Platform(["linux under [tool.purba.platform]: fsat names no test; the nearest is tests"]))
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 17 filtered out; finished in 0.00s
```

`LD_LIBRARY_PATH` is set as `mise run test:rust` sets it.

> [Post pass 1 of #1596, C7](https://github.com/kalonji-tools/purba/pull/1596#issuecomment-7788273171): [`.config/tasks.toml` L203-L205 at `584644c2`](https://github.com/kalonji-tools/purba/blob/584644c2/.config/tasks.toml#L203-L205) decides this line.

</details>

Assisted-by: Claude:claude-opus-5-5

