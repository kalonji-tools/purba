## Post pass 1 of `4d397d63`: 6 breaches, 5 fixed in the body, 1 in the spec, which gains a pointer

Steps 3 and 4 ran in one context, and step 5 in another. Neither context wrote the change.

<details open><summary><a id="pass-1-breaches"></a>Breaches: 6, all in step 5</summary>

Each is fixed by the edit of the body that step 6 of the plan dates, except breach 6.

**1.** "The only one" caller has no probe

- **Claim:** "Once `nearest` gives the name and the form, neither keeps a caller outside query. The only one, [selection query.rs L43-L48], is the copy that this change removes."
- **Where:** body, "What you must decide", first item.
- **Why it breaks the rule:** "the only one" is a "no other X" claim. The rule says that such a claim links a probe whose command shows its matcher. The link shows that one caller exists. It does not show that no other caller exists.
- **What shows it:** the claim is true at the base, but nothing in the body shows that:

  ```console
  $ git grep -n -E '\.names\(\)|\.form\(' a6af83f1 -- crates ':!crates/query/src'
  a6af83f1:crates/selection/src/query.rs:44:            .names()
  ```

- **Fix:** post this grep as a probe at `a6af83f1`, and link it from "The only one".

**2.** L472 and L459 do not hold the quoted words

- **Claims:** "[selection query.rs L472] says `test or alias`" and "the line says `test`, as [L459] does today."
- **Where:** body, "What you must decide", second item.
- **Why it breaks the rule:** a line at a commit must hold the text that the claim quotes. At `a6af83f1`, L472 is `(None, id) => (Kind::IdOrAlias, id),`, and L459 is `(_, id) if !could_be_an_alias => (Kind::Id, id),`. Neither line holds the words. L240 and L241 hold them:

  ```text
  240:                    Kind::Id => ("test", "the nearest is"),
  241:                    Kind::IdOrAlias => ("test or alias", "the nearest is"),
  ```

- **Fix:** also link [selection query.rs L240-L241 at `a6af83f1`](https://github.com/kalonji-tools/purba/blob/a6af83f1/crates/selection/src/query.rs#L240-L241), or say "gives `Kind::IdOrAlias`, which prints `test or alias`".

**3.** "always names one" and "never passes" link nothing

- **Claim:** "Where the project declares an alias, `purba_config::nearest` always names one, so only a `Nearest` that purba never passes reaches the arm."
- **Where:** body, "What you must decide", second item.
- **Why it breaks the rule:** the first half is a fact about a line of a file, and it has no link. "never passes" is a "no X" claim, and it has no probe.
- **What decides it:** the two halves are true at the base.
  - [config `lib.rs` L290-L298 at `a6af83f1`](https://github.com/kalonji-tools/purba/blob/a6af83f1/crates/config/src/lib.rs#L290-L298): "or `None` when `names` is empty", and `min_by_key`.
  - The one `Aliases::new` outside a test passes `purba_config::nearest`:

    ```console
    $ git grep -n -E 'Aliases::new' a6af83f1 -- crates | grep -v '/tests/'
    a6af83f1:crates/selection/src/query.rs:106:    Aliases::new(declared, purba_config::nearest)
    ```

    At the head, this is `crates/selection/src/query.rs:95`.
- **Fix:** link config L290-L298, and post the grep as a probe and link it.

**4.** A fact is labelled a judgement

- **Claims:**
  - "That no line that purba prints changes is a judgement." (body, "What you must decide", second item)
  - "The code of selection adds no behaviour" (body, "Implementation plan", step 1)
- **Why it breaks the rule:** each sentence states a fact. It does not judge. [`CONTEXT.md` "Claim"](https://github.com/kalonji-tools/purba/blob/a6af83f1/CONTEXT.md#claim) defines a claim as a sentence that states a fact, and says that a sentence that judges is not a claim. The rule says that a claim that no probe can decide says that it is unmeasured, and says why. The rule's Downside names this case: "A writer can label a claim a judgement".
  - For the arm `(None, id)`, links decide the fact. These are the links of breaches 2 and 3, and [L451-L454 at `a6af83f1`](https://github.com/kalonji-tools/purba/blob/a6af83f1/crates/selection/src/query.rs#L451-L454).
  - For every other line that purba prints, no probe runs every input. So that part is unmeasured.
  - Step 1 makes the same claim with no link and no label.
- **Fix:** say that the line of the arm does not change, and link what decides it. Say that "no other line that purba prints changes" is unmeasured, because no probe runs every input, and that the tests of step 1 cover the code. Apply the same label to "adds no behaviour" in step 1.

**5.** What `initial` picks links nothing

- **Claim:** "The stand-in `initial` picks `stable`, the second name, so the first alias does not pass it."
- **Where:** body, "Implementation plan", step 1, first test.
- **Why it breaks the rule:** the sentence states what a line of the test file does, and it has no link. In step 3, the same kind of fact links finding 1, which links `initial`. Step 1 links nothing.
- **What decides it:** [`crates/query/tests/alias.rs` L37-L43 at `2c33e7c1`](https://github.com/kalonji-tools/purba/blob/2c33e7c1/crates/query/tests/alias.rs#L37-L43): `names.iter().copied().find(|name| name.starts_with(letter))`.
- **Fix:** link L37-L43.

**6.** Spec: the design review links nothing and is not labelled unmeasured

- **Claim:** "A design review on 2026-12-16 at `97e04d21`."
- **Where:** spec #1588, "Where it came from".
- **Why it breaks the rule:** the sentence states a fact. It has no link, and it does not say that it is unmeasured. The parent map, #1583, says "a design review in another session at `97e04d21`", also with no link. The claim record's own table labels a fact about an unpublished session "unmeasured: the report is not published".
- **Fix:** the spec has a type (Task), so it is frozen. Mark the line with a pointer to the post pass. In the body, under "What you must decide", write a line saying that the review is unmeasured, because it ran in a session and is not published.


**Fixes.** 1 and 3: [the probe of the callers](https://github.com/kalonji-tools/purba/pull/1593#issuecomment-7783327575), linked from "What you must decide", with config L290-L291. 2: the body says that L472 gives `Kind::IdOrAlias`, and links L240 and L241. 4: the body says that no word reaches the arm in purba, and links what decides it; step 1 says that the tests pass at the head ([probe](https://github.com/kalonji-tools/purba/pull/1593#issuecomment-7783361132)) and that the rest is unmeasured. 5: step 1 links L37-L43. 6: the spec gains a pointer to this breach, and the body writes it under "What you must decide".

</details>

<details><summary><a id="pass-1-records"></a>Records (step 3): no breach, 8 judgements</summary>

### The third list: no stale sentence

`mise run list:records` at `4d397d63` prints the same three lists as `/tmp/claude-1588/list-records-4d397d63.txt` (a `diff` of the two prints nothing).
The third list has 169 entries on 108 distinct record lines. No line is stale:

- **No line goes stale through a cited issue.** By [the Confirmation of the record](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/a-record-is-rewritten-not-amended.md?plain=1#L108-L112), a line goes stale when a record waits on an issue that closes. `git grep -n '1588\|1583\|1593' 4d397d63 -- docs` finds no record that cites #1588, its map #1583, or #1593. The only matches are digits inside comment ids.
- **No line names a file that the change deletes or adds.** `git diff --stat a6af83f1 4d397d63` names four `.rs` files. Each one is modified, and none is deleted or added. No `Cargo.toml`, `docs/` or `.bats` file changes.
- **The lines that name a changed file still hold at the head.**
  - [`each-part-is-a-crate.md` L21](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/each-part-is-a-crate.md?plain=1#L21) and [L84](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/each-part-is-a-crate.md?plain=1#L84) say that selection re-exports `Aliases` and `any_of`. [selection `query.rs` L12](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/selection/src/query.rs#L12) still does.
  - [The query record, L31](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L31) cites `query.rs` at the pinned commit `a76e5924`. That fact is frozen at its commit.
  - [The query record, L170-L175](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L170-L175) name `crates/query/tests/alias.rs` and `crates/selection/tests/platform.rs` as the tests of the aliases and of `[tool.purba.platform]`. The change adds its new tests to those two files ([alias.rs L267-L297](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/query/tests/alias.rs#L267-L297), [platform.rs L175-L197](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/selection/tests/platform.rs#L175-L197)).
- **The rule of the record that the change touches still holds.** [The query record, L125](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L125) says: where the project holds an alias, the error of a bare word names the nearest id or the nearest alias, whichever is nearer, and on a tie it names the alias.
  - Production builds `Aliases` with `purba_config::nearest` ([selection `query.rs` L95](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/selection/src/query.rs#L95)).
  - That function names a name for each non-empty list ([config `lib.rs` L293-L298](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/config/src/lib.rs#L293-L298)). So `Aliases::nearest` gives `None` only where no alias is declared.
  - The id wins only when it is strictly nearer, so a tie names the alias ([selection `query.rs` L445-L451](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/selection/src/query.rs#L445-L451)).
- **The other lines name a file that the change does not touch,** or `crates/` as a whole. The change adds no crate, no dependency and no comment that cites a path.

### Judgements

Each check below held only through a judgement.

1. **No commit owes a body.** All three commits have a subject and an `Assisted-by:` trailer, and no body. The `refactor` commit changes the arm `(None, id)` of `resolve` from `test or alias` to `test` ([selection `query.rs` L445](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/selection/src/query.rs#L445)). It also removes `Aliases::names()` and `Aliases::form()`. The reason that no printed line changes is in the pull request body ("What you must decide") and in #1588, and the subject names #1588. [The commit record, L87-L93](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/a-commit-outlives-its-review.md?plain=1#L87-L93), says that a body does not repeat what another location carries. That this reason need not outlive the review in the commit is a judgement ([Confirmation L139-L141](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/a-commit-outlives-its-review.md?plain=1#L139-L141)).
2. **The subjects are in the imperative mood, and `refactor` is the right type.** "let", "hold" and "give" are imperative. `refactor` fits, because the change adds no line that purba prints. The code owner reads both ([Confirmation L136](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/a-commit-outlives-its-review.md?plain=1#L136)). The subject lengths (56, 67 and 68 characters), the `#1588` reference, the trailer and the absence of `Signed-off-by:` are decided by `git log`, so they are not listed here.
3. **The test of the platform's bare word passes before the code, and the critique record asks for a failure.** [The test-critique record, L94-L95](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L94-L95), says that a test added for a finding goes in a push of the tests alone, and that "Its probe shows it fail before the code follows". `a_bare_word_of_a_platform_names_no_alias_of_the_project` ([platform.rs L175](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/selection/tests/platform.rs#L175)) passes on the code before the change ([the probe at `584644c2`](https://github.com/kalonji-tools/purba/pull/1593#issuecomment-7783017002)). It is a characterization test. [L35](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L35) ties the failure to what [TDD asks](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/an-implementation-follows-test-driven-development.md?plain=1#L60-L64), and for code with no new behaviour TDD asks for a test that passes. The check held only through that reading. **Record gap:** the critique record's rule for a later push does not name a characterization test, and its wait table ([L81](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L81)) names one only for the first push. You may want to file this as an issue. This pass posts nothing.
4. **The implementation plan comes before the implementation.** [A change is specified before it is built, L79](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/a-change-is-specified-before-it-is-built.md?plain=1#L79) owes the plan before the implementation. The first commit, `2c33e7c1` (19:09:29 UTC), is a test, and it comes before the draft and its plan (19:10:31 UTC). GitHub opens no draft with no commit ([L13](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/a-change-is-specified-before-it-is-built.md?plain=1#L13)). The body named the tests of step 3 at 19:26:27 UTC, before `584644c2` (19:26:42 UTC). It named the code of step 4 from 19:10:31 UTC, before `4d397d63` (19:30:14 UTC). The times come from a probe. That a test commit is not "the implementation" is a judgement.
5. **Each fact is found once, and crosses as plain data.** [Each fact is found once, L29](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/each-fact-is-found-once-by-the-part-that-sees-it.md?plain=1#L29). The change removes the copy of the aliases that selection held, and its private `nearest`. Query now finds the nearest alias for both the call and the bare word ([alias.rs L184-L190](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/query/src/alias.rs#L184-L190), [L324](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/query/src/alias.rs#L324)). Selection now calls a method on `Aliases`, which holds a function pointer ([alias.rs L22-L24](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/query/src/alias.rs#L22-L24)). `Aliases` already crossed into selection before the change, through `Dials` and `expand`. That it still counts as plain data is a judgement.
6. **A bare word of a platform's query names no alias, and the record does not decide this.** [The query record, L146](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L146), makes such a term a project error. It does not say whether that error names the nearest alias. [L125](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L125) is about the run's query (an invocation error), so I judge that it does not apply here. The change keeps the earlier behaviour: `&[]` becomes `&Aliases::default()` ([selection `query.rs` L953](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/selection/src/query.rs#L953)). The pull request already gives this decision to the person.
7. **The landscape still describes the arrow from selection to query.** [LANDSCAPE.md L79](https://github.com/kalonji-tools/purba/blob/4d397d63/LANDSCAPE.md?plain=1#L79) labels it "the text of a query, and the aliases", and [L59](https://github.com/kalonji-tools/purba/blob/4d397d63/LANDSCAPE.md?plain=1#L59) lists what query does. Neither one named the calls of `names()` or `forms()` before the change. Neither one names "the alias nearest to a word" now. Query already found the nearest alias for a call before the change. That the label stays true without naming the word is a judgement.
8. **The doc comments carry only what the code does not show, and no tester meets a changed form.**
   - The new doc comment of `Aliases::nearest` ([alias.rs L181-L182](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/query/src/alias.rs#L181-L182)) gives the order of the pair and the source of `nearest`. That this is the minimum ([an unpublished comment, L51](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/an-unpublished-comment-carries-what-no-other-location-carries.md?plain=1#L51)) is a judgement.
   - `Term::of` says that `aliases` "holds each alias that expanded the tree" ([selection `query.rs` L278-L280](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/selection/src/query.rs#L278-L280)). It holds every declared alias. The comment before the change said the same, so this is not a breach. Step 1 may want to improve the words.
   - [A form that a tester meets is rated blind, L28-L36](https://github.com/kalonji-tools/purba/blob/4d397d63/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L28-L36): no rating is owed, because no line that purba prints changes. The Linux `wheel` and `rust` jobs of [CI run 49885238196](https://github.com/kalonji-tools/purba/actions/runs/49885238196) at `4d397d63` pass, and they run every `.bats` file unchanged. The macOS jobs were still pending during this pass, so the macOS run is unmeasured. That no printed line outside the `.bats` files changes is a judgement.


</details>

<details><summary><a id="pass-1-prose"></a>Prose (step 4): no breach, no record line to judge</summary>

**Result: no breach, and no judgement. No record line to judge.**

```console
$ mise run list:records -- --added 'docs/decisions/*.md'
[list:records] $ scripts/list-records.sh --added 'docs/decisions/*.md'
$ echo $?
0
```

At `4d397d63` the command prints no line, because the change adds no record line. `git diff --stat a6af83f1 4d397d63` names only four `.rs` files under `crates/`, and no file under `docs/decisions/`.

</details>

<details><summary><a id="pass-1-claims"></a>Claims (step 5): 6 breaches, 5 judgements</summary>

The breaches are in the part "Breaches".

## Judgements

Each check below held only through my judgement.

- **"No `.bats` file changes."** (step 1) It links nothing. `git diff --name-only a6af83f1 4d397d63 -- '*.bats'` prints no line, so it holds. That the pull request's own file list decides it, with no probe, is a judgement.
- **"The first commit, `2c33e7c1`, precedes this plan".** The command is in the body, not in a probe comment, and it names no head. Its output matches: `git log -1 --format=%cI 2c33e7c1` gives `2026-12-16T20:09:29+01:00`. The plan's time is the time that the pull request opened, `2026-12-16T19:10:31Z`, and the body held step 1 at that time (`userContentEdits`). The body does not give that time. That an inline command, plus the time that the pull request opened, decides the claim is a judgement.
- **"these tests cover it"** (step 1). Each cited line holds an assertion on a nearest alias, part, name or file at `a6af83f1`. That each test reaches the changed line is a judgement: I traced it by reading the code, and no coverage run shows it.
  - selection `tests/query.rs` L140 and L321 → `nearest_path` → `nearest_parts`;
  - L257 → `nearest_parts` at src L893;
  - L342 → src L914;
  - L366 → src L944;
  - `tests/aliases.rs` L217-L264 → `resolve`.
- **"a platform's query expands no alias ([L151-L156])".** The lines parse the text and push the tree with no expansion. That nothing later expands it depends on my reading of `leave_out` ([L971 at `2c33e7c1`](https://github.com/kalonji-tools/purba/blob/2c33e7c1/crates/selection/src/query.rs#L971) passes `&[]`). That is a judgement.
- **The probe of the mutants decides "each mutant below fails a test".** Its command is `bash run.sh`, and it does not show the script. Under each mutant, cargo's own line `error: test failed, to rerun pass …` shows a test failure, and not a build failure. That this line decides the claim, with no script shown, is a judgement.


### Outside step 5 (for the reviewer)

The probe of the mutants ([7783126891](https://github.com/kalonji-tools/purba/pull/1593#issuecomment-7783126891)) ends: "`reverse` fails only the tie of step 3, and `platform` only the bare word of a platform of step 3."

Its run does not decide "only". The command has no `--no-fail-fast`, so cargo stops at the first target that fails. Under `swap`, `first` and `reverse`, the run stopped at `-p purba-query --test alias`, so no test of `purba-selection` ran. The body does not repeat "only", so this is no breach of step 5. [The claim record](https://github.com/kalonji-tools/purba/blob/a6af83f1/docs/decisions/a-claim-links-what-decides-it.md#confirmation) gives the claims of a probe to the reviewer.


[The probe of the mutants with `--no-fail-fast`](https://github.com/kalonji-tools/purba/pull/1593#issuecomment-7783327024) replaces it, and the first probe is marked and minimized.

</details>

<details><summary><a id="pass-1-improve"></a>Remove or improve: 1 item done, 2 left as they are</summary>

- The doc of `Term::of` says that `aliases` holds each alias that expanded the tree ([selection query.rs L278-L280](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/selection/src/query.rs#L278-L280)). It holds each alias that a bare word may name: those of the project, or none for a platform's query. Step 7 of the plan rewrites it.
- `stage_one_for` takes five parameters, and three of them are dials ([L665-L671](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/selection/src/query.rs#L665-L671)). It could take `&Dials`. Left as it is: the issue asks for no change to it. That is a judgement.
- `Aliases` holds a private field `nearest` and gives a method `nearest` ([alias.rs L23](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/query/src/alias.rs#L23), [L184](https://github.com/kalonji-tools/purba/blob/4d397d63/crates/query/src/alias.rs#L184)). A caller meets only the method. Left as it is. That is a judgement.

</details>

<details><summary><a id="pass-1-lists"></a>Lists of records: 21 on every pull request, 72 named by this change, 169 lines that may hold a stale sentence</summary>

`mise run list:records` at `4d397d63` prints the three lists again. The 169 lines name 108 distinct lines of a record.

</details>

<details><summary><a id="pass-1-coverage"></a>Coverage</summary>

### Steps 3 and 4


**Read:**

- The diff `a6af83f1..4d397d63`, and the three commit messages.
- Issue #1588 (its type is `Task`), and the body and edit history of pull request #1593.
- These comments on #1593: the red run, the step-3 probe, the critique (its findings only), and the mutants (first line only).
- The query record, in full.
- These records, from the Decision Outcome through the Downside:
  - `a-change-is-specified-before-it-is-built`
  - `an-implementation-follows-test-driven-development`
  - `a-test-critique-reads-a-changes-tests-before-its-code-is-pushed`
  - `an-unpublished-comment-carries-what-no-other-location-carries`
  - `one-pull-request-answers-one-issue`
  - `each-fact-is-found-once-by-the-part-that-sees-it`
  - `a-concerns-shared-names-may-live-in-a-part`
  - `each-part-is-a-crate`
  - `purba-divides-by-responsibility-and-not-by-language`
  - `a-gate-refuses-each-invariant-a-tool-can-see`
  - `a-line-names-its-kind-in-the-glossarys-words`
  - `command-lends-one-parse-to-selection-and-assertion`
- `a-record-is-rewritten-not-amended` and `a-commit-outlives-its-review`, Decision Outcome and Confirmation.
- These records, Decision Outcome without the Downside:
  - `a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided`
  - `a-gate-owns-the-mechanical`
  - `a-location-inherits-its-readers`
  - `a-record-names-every-location-where-it-applies`
  - `a-register-belongs-to-one-location`
  - `liability-is-recorded-from-the-act-that-makes-it-true`
  - `the-agent-that-marks-a-pull-request-ready-watches-it`
  - `the-glossary-stays-open-and-a-gate-rewrites-each-word-it-avoids`
- Parts of these records:
  - `purba-reads-configuration-from-six-levels`: the lines about aliases, queries, dials and the nearest name.
  - `a-failures-kind-is-what-the-part-that-first-sees-it-observes`: L95-L125.
  - `a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test`: L41.
  - `an-artifact-holds-the-minimum-that-conveys-its-point`: L27-L56.
  - `purba-meets-the-next-trait-solver-before-it-stabilizes`: L46-L70.
- Each of the 108 distinct lines on the third list.

**Read only in part:**

- For each of the 93 records on the first two lists, the first rule of its Decision Outcome.
- A grep of each of those Decision Outcomes for `nearest`, `alias`, `edit distance` and `one edit`. The grep found nothing more about this change.

**Not read in full:**

- The Decision Outcomes of about 70 records that the change names through `crates/**` or `crates/selection/**`, such as interrupts, fixtures, stocks and parsing limits. Their first rules concern no code that the change touches.
- On the first list: `a-blind-rating-…`, `a-claim-links-what-decides-it` (step 5 reads it), `an-artifact-is-rewritten-until-its-direction-is-agreed`, `an-outside-contribution-is-applied-not-merged` and `purba-supports-a-python-with-two-years-left`.
- `LANDSCAPE.md` outside the lines about query and selection.

**Not measured:**

- I ran no test. The test results come from the CI run named above.
- The macOS jobs of that run were pending when I read it.


### Step 5


**What I read:**
- `docs/agents/post-pass.md` at the head.
- The claim record in full.
- The entries "Claim" and "Probe" of `CONTEXT.md`.
- The pull request body at head `4d397d63`, and its `userContentEdits`.
- The body of the spec #1588, its type (Task), and its parent #1583, read only for the line about the design review.
- The diff `a6af83f1..4d397d63`, and the files that each of the three commits changes.
- The red run (7782539957), the probe of step 3 (7783017002) and the probe of the mutants (7783126891), each in full.
- From the test critique (7782972555): its summary, findings 1 and 2, "No finding in the rest of the spec", "A repeat", "A wrong layer", "A wrong reason", the practices, and the start of its probes.

**What I checked:**
- Each line that the body cites, at `a6af83f1`: selection src L43-L48, L151-L156, L459, L472; selection tests `aliases.rs` L77, L88, L217-L264; query tests `alias.rs` L251-L264; `aliases.bats` L149-L169; selection tests `query.rs` L140, L257, L321, L342, L366; `a-change-is-specified-before-it-is-built.md` L13.
- Each line that the spec cites, at `97e04d21`: selection src L20-L26, L43-L48, L448-L471, L556, L564-L567, L900, L930; query src `alias.rs` L325-L329; config L238-L246.
- The three callers of the private `nearest` at `97e04d21`, by grep.
- `alias.rs:293` at `584644c2` is the tie test.
- The five mutants of the probe match the five that step 5 lists, and the line that each replaces is at the head.
- The step 4 descriptions against the diff: `Aliases::nearest`; the removal of `names()` and `form()`; `Query { tree }`; `aliases` through `stage_one_for` and `Term::of` to `resolve`; `Aliases::default()` for a platform; the three callers of `purba_config::nearest`; no private `nearest` left in selection.

**What I did not measure:**
- I ran no cargo test, no mutant and no wheel. The post pass runs no probe again.
- I did not read probes B to E of the test critique.
- I did not judge the critique's own claims, except where the body cites them.
- I did not check `closingIssuesReferences`.
- I did not judge the claims of the parent map #1583.

### Not measured

- The macOS jobs of [CI run 49885238196](https://github.com/kalonji-tools/purba/actions/runs/49885238196) at `4d397d63` were pending during the pass.
- The pass read the Decision Outcome of about 25 records in full or in part. For the other records of the first two lists, it read the first rule and searched each for `nearest|alias|edit distance|one edit`.

</details>
