## Post pass 1 of `fd147570`: 10 breaches, eight for step 7 to fix, two for the person to decide

Three contexts that did not write the change ran steps 3, 4 and 5, in parallel.

<details open><summary><a id="pass-1-breaches"></a>Breaches: 10, two of records, two of prose and six of claims</summary>

**R1. Five records link the issue that the spec says no record links.** The third line of "Done when" in [the spec](https://github.com/kalonji-tools/purba/issues/1558) says "no record links this issue". Six lines link [its Resolved comment](https://github.com/kalonji-tools/purba/issues/1558#issuecomment-7751349626): [the record of a case, L103](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md?plain=1#L103), [of a test's inputs, L65](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-test-names-the-fixture-of-each-input.md?plain=1#L65), [of a fixture that yields, L60](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/execution-refuses-a-fixture-whose-function-yields.md?plain=1#L60), [of an async fixture, L49](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L49), and [of a stock's undo, L81 and L84](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L81-L84). The records of the earlier ratings link their Resolved comments the same way, as [the record of a stock's undo, L83](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L83) does, and only that comment holds the pick. Unfixed: it goes to "What you must decide".

**R2. Two records say that a line names the line of a `def`, and for a decorated function the line names its first decorator.** [The record of an async fixture, L49](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L49), and [the record of a stock's undo, L84](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L84). `def_place` reads `co_firstlineno` ([`lib.rs` L973-L987](https://github.com/kalonji-tools/purba/blob/fd147570/crates/fixtures/src/lib.rs#L973-L987)). The Downside of the stock record states it for a decorated class and a decorated `async` method only ([L185](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L185)). Step 7 fixes it: a Downside in the record of an async fixture, and "a decorated method" at L185.

<details><summary>The probe of R2, on the wheel of <code>fd147570</code></summary>

From the root of a checkout of `fd147570`, under `mise exec --`: `maturin build --quiet`, then a venv that installs the wheel. Then, in a folder whose `pyproject.toml` holds `[tool.purba]`, with this `test_deco.py`:

```python
from purba import Fingerprints, Samples, use


def deco(function):
    return function


@deco
async def pool() -> int:
    return 1


def test_query(db: int = use(pool)) -> None:
    got = db
    assert got == 1


async def later() -> int:
    return 1


class Lazy(Samples[int], Fingerprints[int]):
    @deco
    def sample(self) -> int:
        return later()  # type: ignore[return-value]

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


def test_stock(n: int = use(Lazy)) -> None:
    got = n
    assert got == 1
```

```text
$ purba test_deco.py; echo "exit $?"
test_deco.py::test_query project error: pool at test_deco.py:8, the fixture of db, is async, and purba runs no async fixture yet: make pool a sync function
test_deco.py::test_stock project error: Lazy.sample at test_deco.py:23 gave a coroutine, and purba runs no async method yet: make sample return the value
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q
exit 4
```

Line 8 and line 23 hold `@deco`. The `def` of each sits on the next line.

</details>

**P1. A sentence of the stock record leaves out its subject and its verb.** [L84](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L84) writes "So `App.sample at …`." against [the prose record, L48](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md?plain=1#L48). The bullet above it writes "So a stock that lacks `discard` gives `…`". Step 7 fixes it.

**P2. A sentence of the stock record holds two ideas, and its "which" reads two ways.** [L84](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L84): "The person picked the words of `sample` and `discard` after a blind rating, which no other method reached", against [the prose record, L49](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md?plain=1#L49). "Reached" also says more than the rating does, as C3 says. Step 7 fixes it.

**C1. The body quotes a call that is not the code at the line it links.** [`run.py` L875](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/forms/both/run.py#L875) reads `difflib.get_close_matches(key, [p.name for p in params], n=1)`, and the body quotes `difflib.get_close_matches(key, names, n=1)`. In that file, `names` is one string. Step 7 fixes it.

**C2. The other answer of the near parameter links an open pull request, and leaves out a difference.** The body links [the pull request of the lines of a case](https://github.com/kalonji-tools/purba/pull/1565), not a line at a commit. At its head, [`crates/config/src/lib.rs` L248-L269 at `bfb1918a`](https://github.com/kalonji-tools/purba/blob/bfb1918a/crates/config/src/lib.rs#L248-L269) says that in a tie, `close` names the first name, where `difflib` names the one that sorts last. Step 7 fixes it.

**C3. The body says that no seed reached another method, and its link says only that no seed made one give a coroutine.** The rated runner calls `App.fingerprint` around each check ([`run.py` L2242-L2251 at `9a30fdfa`](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/forms/both/run.py#L2242-L2251)). Step 7 fixes the body, and the record line of P2.

**C4. The body says that the spec names neither `open` nor `checkpoint`, and the spec names both.** Its row that links `lib.rs` L1148-L1155 names them. What the spec does not give is their way out. "As the prototype did" links nothing, and [`run.py` L2448 at `9a30fdfa`](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/forms/both/run.py#L2448) decides it. Step 7 fixes the body. The Resolved comment holds the same sentence, so it goes to "What you must decide".

**C5. The red run of step 1 does not reach the lines under a suppression.** A failed `diff … || false` stops a test of bats, so the second runs of [`use_refused.bats` L253-L268](https://github.com/kalonji-tools/purba/blob/c7d39797/tests/use_refused.bats#L253-L268) and [`strictness.bats` L435-L442](https://github.com/kalonji-tools/purba/blob/c7d39797/tests/strictness.bats#L435-L442) did not run. Probe E of [the test critique](https://github.com/kalonji-tools/purba/pull/1567#issuecomment-7751825282) decides them. Step 7 fixes the body.

**C6. The spec says that the runner of the prototype refuses none of the faults ① to ④, and no probe shows it.** Its last Facts row links [`run.py` L802-L810](https://github.com/kalonji-tools/purba/blob/bb38b4ed/prototypes/1015-form/run.py#L802-L810) and [L826-L850 at `bb38b4ed`](https://github.com/kalonji-tools/purba/blob/bb38b4ed/prototypes/1015-form/run.py#L826-L850), which hold only the words of ⑤ to ⑧. A claim that code does not do a thing needs a probe. Unfixed: the spec has a type, so it goes to "What you must decide".

</details>

<details><summary><a id="pass-1-records"></a>Records (step 3): 2 breaches, 11 checks that held only through a judgement</summary>


Each item is a judgement.

- **J1. A fact in the diff has no row in the Context table.** [A claim links what decides it, L76-L78](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-claim-links-what-decides-it.md?plain=1#L76-L78) puts each fact in a `| fact | source |` table. The diff adds facts with a link in the sentence and no row: "The person picked these words after a blind rating" (five records), "which no other method reached" (stock L84), and "A rater who followed the way out alone met a failed check" (stock L186). Merged records do the same: stock L83, L115 and L185, and the record of a case, L93 and L144. I judge that the rule holds by that practice.
- **J2. The new links are of the second kind.** [The Confirmation of a decision record is rewritten, L108-L112](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-record-is-rewritten-not-amended.md?plain=1#L108-L112) keeps a link to an issue where a measurement was made. I judge that a link to the Resolved comment, where the person picked, is that kind, and that no record goes stale by it. R1 is the spec's stricter line.
- **J3. The links are titled "a blind rating", not by the question of #1558.** [L70-L74](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-record-is-rewritten-not-amended.md?plain=1#L70-L74) allows a link titled by its question. Merged records title links to a Resolved comment by what it holds, and `Quality` passed at `fd147570`. I judge that the rule holds.
- **J4. `fd147570` rewrites five records and has no body.** [A commit message outlives its review, L102-L107](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-commit-outlives-its-review.md?plain=1#L102-L107) asks a rewrite to say what was wrong before, unless the diff shows it. The diff shows "wait on the rating" replaced by the picked words. I judge that no body is owed.
- **J5. The subject of `e47d8f59` names the test critique, a review artifact.** "check the edges that the test critique names (#1558)" still says what the commit does, and `.config/cliff.toml` skips a `test` commit, so no changelog shows it. I judge that [L52](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-commit-outlives-its-review.md?plain=1#L52) holds. The other subjects follow the form: type and scope, imperative, 67 to 69 characters, `(#1558)` at the end, `Assisted-by: Claude:claude-opus-5-5`, no `Signed-off-by:`, author `snregales-agent`.
- **J6. The probe of step 1 follows the push of the tests.** [An implementation follows test-driven development, L49-L50](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/an-implementation-follows-test-driven-development.md?plain=1#L49-L50) posts the probe, then pushes the test alone. `c7d39797` was pushed before the pull request opened at 22:11:19Z, and the probe posted at 22:11:47Z. A probe on the pull request cannot come before its first push, and the body says why the first commit precedes the plan. I judge that the order holds. The rest of the order holds by the times:

  | event | UTC |
  |---|---|
  | body with plan steps 1, 2, 4, 5 and 6 | 22:11:19 |
  | critique of `c7d39797` | 22:23:25 |
  | body with plan step 3 | 22:23:56 |
  | commit `e47d8f59` (the critique's tests) | 22:25:02 |
  | probe of `e47d8f59` | 22:25:54 |
  | push of `e47d8f59` alone (first run) | 22:26:03 |
  | commit `40d5d103` (code) | 22:26:18 |
  | commit `fd147570` (records) | 22:26:38 |
  | push of `40d5d103` and `fd147570` (first run) | 22:30:16 |

  `e47d8f59` adds only the tests of F1 to F4, so it owes no new critique ([L98-L99](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L98-L99)).
- **J7. Two edges print words that no seed rated.** A `functools.partial` prints no location, and a fixture with only `*items` prints `spread takes no parameter` (`tests/use_refused/test_key.py` L20, L34). [A form that a tester meets is rated blind, L34](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L34) asks a rating of a picked form. I judge that each edge applies a rated form, and owes no rating.
- **J8. No record adds the forms that lost (the sketch, "where", "way out") to Considered Options.** The change of #1551 added none either, and "both" holds the top mean on each seed, so [L79](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md?plain=1#L79) asks no reason. I judge that no rule asks for them.
- **J9. Async L49 ends "as the line of a fixture that yields does".** The line of a fixture that yields names the line of its first `yield`, not of its `def`. I judge that the sentence holds, as both lines name the fixture, a location and the input. Item I1 proposes clearer words.
- **J10. The way out of `stock-parameter-set` also prints under a suppression.** The suppressed line of `value-by-position` prints its way out too (`tests/use_refused.bats`, the line of `${use}`). I judge that [a suppression is an outcome, L60](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L60) holds.
- **J11. The stale-sentence list.** I read each line that names one of the five records, `strictness.bats`, `use_refused.bats` or `crates/fixtures/`: 56 entries, and the five entries "links #1558". Each links a record by its title, which did not change, or at a frozen commit, and none quotes the changed words. 323 entries, on 284 lines, name only `tests/`, `crates/`, `lib.rs`, `docs/` or `docs/decisions/`. I searched those 284 lines for `fixtures`, `use_refused`, `strictness`, `coroutine`, `async`, `stock-parameter`, `no parameter` and `key that`, and read the 17 that matched. None goes stale by this change. I judge the rest stale-free as a group, because a directory name alone does not tie a line to this change.


</details>

<details><summary><a id="pass-1-prose"></a>Prose (step 4): 2 breaches, 12 checks that held only through a judgement</summary>


1. **One idea: "…, words that the person picked after a blind rating".** [Stock record L81](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L81) ends with "`give each value …`, words that the person picked after [a blind rating]". [Yields record L60](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/execution-refuses-a-fixture-whose-function-yields.md?plain=1#L60) ends with "`through pool → app`, words that the person kept after [a blind rating]". I judged that the phrase tells where the quoted words come from, so each sentence gives one idea. [The case record L93](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md?plain=1#L93) on `main` has the same shape: "…, as the person picked after [a blind rating]". P2 is different: its clause gives a fact about other methods.
2. **"line" in two senses in one sentence.** [Async record L49](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L49): "The line names the fixture, the file and line of its `def`". [Stock record L84](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L84): "The line of a method … names the line of its `def`". The first "line" is printed output, and the second is a source line. None of the four reported rules asks for one sense for each word. [The role record L37](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-record-names-the-role-not-the-kind-of-entity.md?plain=1#L37) asks it only of "Agent". L83 of the stock record does the same on `main`. So I judged it no breach. "line number", as on [yields record L60](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/execution-refuses-a-fixture-whose-function-yields.md?plain=1#L60), would remove the second sense.
3. **No part left out: a method name in place of "the line of".** Stock record L84: "`discard` and `restore` end with `…`" and "The fingerprint after `restore` says `…`". [Stock record L206](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L206): "the line names the method's `def`". Each drops "the line of". I judged that the lead-in of the bullet sets that frame, so the reader supplies it. L83 on `main` does the same: "A method that is an `async` generator function `is async and yields`". Pass 2 of #1562 drew the same line.
4. **"that form" on [case record L103](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md?plain=1#L103).** "The person picked that form, and these words". The new L102 now sits between "that form" and its noun, `(shelves.py:8)` on L101. A reader can take "that form" as the ending that L102 names. I judged that "that" points back past L102, because "these words" takes the block below. The sentence gives one act on two objects, so I judged it one idea. A rewrite that removes the doubt: "The person picked the form of another file, and these words, after [a blind rating](…)."
   - The same rating kept `main`'s words for both the line of another file and the `→` join. L103 says "picked" for the first, and yields L60 says "kept" for the second. Both verbs are true of a choice of the version "both", so I judged it no breach.
5. **"these words" on [async record L49](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L49).** The sentence before it is about Python's warning. I judged that "these words" points to the block after it, as on the base, where the sentence was "The words wait on [the rating]".
6. **A claim of shape: "as the line of a fixture that yields does" on async record L49.** The edit puts "the file and line of its `def`" inside this comparison. The line of a fixture that yields names "the file and line number of its first `yield`" ([yields record L60](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/execution-refuses-a-fixture-whose-function-yields.md?plain=1#L60)), not a `def`. I judged that "as … does" compares the shape: fixture, place, input. Step 3 owns whether the cross-reference holds. To remove the doubt, end the lead-in after "its input".
7. **One idea, three endings: [key record L65](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-test-names-the-fixture-of-each-input.md?plain=1#L65).** "The line ends with the parameter that `difflib.get_close_matches` finds near the key, as …, or else with each parameter, as …, or with `cat takes no parameter`." I judged it one idea: what the line ends with. The third ending has no condition of its own. It reads as "each parameter" when there is none, and [`lib.rs` L545](https://github.com/kalonji-tools/purba/blob/fd147570/crates/fixtures/src/lib.rs?plain=1#L545) does that.
8. **The Downside on [stock record L186](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L186).** I judged each point below no breach of a reported rule. Each is a place where the prose can be clearer.
   - "The tester also sets that fixture's parameter to the subclass" states as a fact what the tester must do. 81 lines of the records on `main` use "must". "So the tester must also set …" says it.
   - "still takes the base class, so the case meets two stocks" gives a cause and its result. I judged it one idea, as "Fixtures closes a coroutine, so Python warns …" on `main`. In that sentence, "the stock" and "the base class" name one class. A reader can take them as two.
   - "who followed the way out alone" reads as "only the way out", since "alone" follows the noun. "only the way out" has one reading.
   - "a failed check": the failure was the expectation `count == 2`, which read 1 ([rater 1, L58](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/rater1_scores.md?plain=1#L58)). The glossary word is "expectation", and "check" also starts "strict check". No `_Avoid_` line names "check", so [the glossary record, L75](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-term-belongs-to-the-glossary.md?plain=1#L75) does not refuse it.
   - "half of the fix" is not a measure. It is the rater's word and the rating comment's word.
9. **"a probe" that links a file.** Stock record L186 links `redteam.txt` L19-L32 as "a probe". [The glossary, L249](https://github.com/kalonji-tools/purba/blob/fd147570/CONTEXT.md?plain=1#L249) says a probe is a comment. `main` links a prototype file as a probe on [a-failures-kind L25](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L25) and [a-case-sits L15](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-case-sits-in-the-module-of-its-test.md?plain=1#L15). The file holds output under a heading for each step, and no head. The SHA in the link gives the head. I judged it no new breach.
10. **"Its line" on stock record L81.** "It" points to "A key or a value by position in a stock's `use(…)`". "Its line" is the line of that value, which is the line of `stock-parameter-set`. I judged the pronoun clear.
11. **The active voice.** Each added sentence names who acts. The command finds no added passive: at the base and the head, the five records hold 0, 0, 0, 0 and 3 passive sentences. "The person picked" names the kind. [The role record, L34](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-record-names-the-role-not-the-kind-of-entity.md?plain=1#L34) lets a line about who decides name the kind.
12. **No wordy or formal word.** `mise run lint:records` reports 0 formal words in the corpus at the head. I read no wordy word in the added sentences.


</details>

<details><summary><a id="pass-1-claims"></a>Claims (step 5): 6 breaches, 11 checks that held only through a judgement</summary>


1. **Body, item 2: "Step 4 calls that function, so the line names what the rated version named."** No link for the head. I read [`lib.rs` L537-L542 and L589-L598 at `fd147570`](https://github.com/kalonji-tools/purba/blob/fd147570/crates/fixtures/src/lib.rs#L537-L598): `near` calls `get_close_matches(key, names, 1)` on each parameter whose kind is not `VAR_*`. The rated version passes the same names (`run.py` L779-L784, L875). Both keep the default cutoff of 0.6. The claim held, but only because I read the code. It also depends on C1.
2. **Body, item 3: "`restore` ends as `discard` does, and the fingerprint after `restore` as `sample` does, as the spec says."** It does not link the spec. The spec is the issue that the body closes. Its "The forms" says: "A fingerprint takes the way out of `sample`, and a `restore` that of `discard`", and "after restore". The claim held.
3. **Body, item 1: "You picked the words, the version "both", in the session".** The Resolved comment says "The person picked these words, the version "both", on 2026-12-15." The link gives a date, not a session. I judged that they agree.
4. **Body, the note on the first commit: "The first commit, `c7d39797`, precedes this plan".** [L13 at `99deeb05`](https://github.com/kalonji-tools/purba/blob/99deeb05/docs/decisions/a-change-is-specified-before-it-is-built.md?plain=1#L13) decides the reason. Nothing links the order. GraphQL gives `c7d39797` committed at 2026-12-15T22:10:19Z, and the pull request created with its body at 22:11:19Z. The order held. I judged that the order needs no link of its own.
5. **Body, step 1: "a new fixture … with two parameters, each far from the key, reaches the list".** "Far" is a ratio, but step 1 links no probe for it. Probe D of the critique gives `width` 0.222 to `rows` and 0.0 to `cols`. The claim held through a probe that step 1 does not link.
6. **Body, step 3: "The lines of F1, F2 and F4 fail today, since `main` prints no location and no way out."** "No location" fits F1 only. The key lines of F2 carry `(line 63)`. The spec's "way out" column includes the ending of a key (row ⑤), so "no way out" fits F2 and F4. I read the sentence as a whole and judged that it holds.
   The probe of step 3 says that six fail "each for the reason that step 3 gives". Tests 6 and 10 hold no line of step 3, because `e47d8f59` changes neither of them. They fail on the words of step 1. The body does not rely on that sentence of the probe. The reviewer can ask for it to be fixed.
7. **Body, step 4.** Step 4 links nothing. It describes the diff of this pull request, and the diff decides it. I checked each item against `git diff 99deeb05 fd147570 -- crates/fixtures/src/lib.rs`. Each item held. That includes "as the line of `stock-left-changed` does": both lines call `at(&class, …, root)`.
8. **Body, step 5: "Five records hold words that wait on the rating."** Each of the five links holds at `99deeb05`, and the head drops each bare link to #1558. The count has no probe. `git grep -n 'issues/1558' 99deeb05` finds these five files and no other, so the count held. The URL of the fifth record highlights L208 only. "at L81-L82" has no link, but L81-L82 hold the kinds of ③, ④ and ⑥, whose words L208 leaves to the rating. "whose `→` the rating kept" held: the Resolved comment keeps `main`'s words for line ⑦, and they use `→`.
9. **Spec, the Question: "The lines below are what `main` at `f8b65c58` printed for the seeds below, and `99deeb05` has the same words."** No probe of a run at `f8b65c58`. The Facts rows decide each word at `99deeb05` by its code lines, and the spec says that the line numbers are stand-ins. `git diff f8b65c58 99deeb05 -- crates/fixtures/src/lib.rs` changes none of the words of the nine lines. I judged that the code lines decide the claim.
10. **Spec, Criteria: "The rating takes the criterion of [the rating of the lines of a case](https://github.com/kalonji-tools/purba/blob/bb38b4ed/prototypes/1015-form/rating-1554/ratings/RATER_PROMPT.md?plain=1#L40)."** L40 says "which case, test or module to change". The spec's row says "which fixture, stock or `use(…)` to change". I judged this an adaptation of the same criterion to the lines of this rating.
11. **Resolved comment: "The lines of the pick, as the version "both" printed them ([`redteam.txt` L37-L69](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/redteam.txt?plain=1#L37-L69), each fourth line)".** The nine lines match L37, L41, … L69. But the block leaves out the `project error: ` that comes before the words on L41, L45 and L49. I judged it a quote of the words alone.


</details>

<details><summary><a id="pass-1-improve"></a>Remove or improve: eight items, and nothing to remove</summary>


- **I1.** Async L49: write "The line names the fixture and the file and line of its `def`, then its input." Then drop "as the line of a fixture that yields does", or say what the two lines share.
- **I2.** Async record: say that a fixture with no code of its own, such as a `functools.partial`, names no location. `test_sized` and `test_sized_lazy` check it. The Downside of R2 can carry it.
- **I3.** Two lines now say "did you mean" by two measures. The line of a tag uses `purba_config::nearest` ([`crates/config/src/lib.rs` L241-L246](https://github.com/kalonji-tools/purba/blob/fd147570/crates/config/src/lib.rs#L241-L246)), the least edit distance with no cutoff. The line of a key uses `difflib.get_close_matches`, a ratio with a cutoff of 0.6. The body names only `close` of the open pull request #1565. Name `nearest` too, under "What you must decide".
- **I4.** The body lists the unrated words of `open`, `checkpoint` and the first fingerprint. It can also list the two edges of J7.
- **I5.** The doc comment of `Undone::call` ([L1272](https://github.com/kalonji-tools/purba/blob/fd147570/crates/fixtures/src/lib.rs#L1272)) says "whose class is `<name>`", but `name` is no longer a parameter. Say "the qualified name of its class".
- **I6.** `let at = at(&class, method, root);` ([L1303](https://github.com/kalonji-tools/purba/blob/fd147570/crates/fixtures/src/lib.rs#L1303)) gives a local the name of the function `at`. Give the function a name of its own, such as `rooted_at`.
- **I7.** The stock record adds a Confirmation line for the location and the way out ([L206](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L206)). The record of an async fixture ([L64-L66](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L64-L66)) and the record of a test's inputs ([L89-L90](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-test-names-the-fixture-of-each-input.md?plain=1#L89-L90)) add none. Add one line to each.
- **I8.** When the commits are reduced, fold `e47d8f59` into `c7d39797`, so that no subject names the test critique.

Nothing in the diff can be removed. `located` takes the place of two copies of the same closure.


</details>

<details><summary><a id="pass-1-lists"></a>Lists of records: 21 on every pull request, 79 named by this change, and 384 lines that may hold a stale sentence</summary>

- [A blocked test has no outcome](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-blocked-test-has-no-outcome.md)
- [A case of each kind checks that no failure prints as another kind](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md)
- [A case of each strict check shows its refusal and its departure](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md)
- [A case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md)
- [A case sits in the module of its test](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-case-sits-in-the-module-of-its-test.md)
- [A concern's shared names may live in a part](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-concerns-shared-names-may-live-in-a-part.md)
- [A failure's kind is what the part that first sees it observes](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md)
- [A figure in a record is a fence GitHub renders](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-figure-in-a-record-is-a-fence-github-renders.md)
- [A gate refuses each invariant a tool can see, from the first code it reads](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-gate-refuses-each-invariant-a-tool-can-see.md)
- [A KeyboardInterrupt that no signal caused is the test's own raise](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-keyboardinterrupt-that-no-signal-caused-is-the-tests-own-raise.md)
- [A known failure is an outcome, and fails its case once each expectation holds](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds.md)
- [A line names its kind in the glossary's words](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-line-names-its-kind-in-the-glossarys-words.md)
- [A load that raised names the top-level line where it stopped, and the frame that raised](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised.md)
- [A loaded module joins sys.modules under its file's name, without .py](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-loaded-module-joins-sys-modules-under-its-files-name.md)
- [A module resets at its top, and purba has no `@before` and neither calls nor refuses `setup_module` or `setup_function`](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function.md)
- [A new question gets a new record](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-new-question-gets-a-new-record.md)
- [A panic inside a test gives that test an internal error](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-panic-inside-a-test-gives-that-test-an-internal-error.md)
- [A part-of-speech tagger decides the tense rule](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-part-of-speech-tagger-decides-the-tense-rule.md)
- [A process that a test forks has the signal handlers it has without purba](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-process-that-a-test-forks-has-the-signal-handlers-it-has-without-purba.md)
- [A decision record is rewritten, not amended](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-record-is-rewritten-not-amended.md)
- [A record names its area, and docs/README.md lists the records by area](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-record-names-its-area-and-docs-readme-lists-the-records-by-area.md)
- [A record names the role, not the kind of entity, unless the kind is what it decides](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-record-names-the-role-not-the-kind-of-entity.md)
- [A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md)
- [A run exits 0 only when it checked something and every case passed or is a known failure](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md)
- [A suppression is an outcome and not a switch](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md)
- [A term belongs to the glossary](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-term-belongs-to-the-glossary.md)
- [A test carries a # purba: comment for what purba alone reads, and a piece for what Python runs](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs.md)
- [A test carries only purba's own decorators](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-test-carries-only-purbas-own-decorators.md)
- [A test causes an internal error through a switch that only a test build carries](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md)
- [A test with no `case(…)` names the fixture of each input](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-test-names-the-fixture-of-each-input.md)
- [A test names two values of one type by two fixtures](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-test-names-two-values-of-one-type-by-two-fixtures.md)
- [A test returns nothing, and the first part that sees a breach of a test refuses it](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md)
- [A test that selection refuses prints before any test runs](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-test-that-selection-refuses-prints-before-any-test-runs.md)
- [A test with cases has no default and no duplicate case](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-test-with-cases-has-no-default-and-no-duplicate-case.md)
- [A tester reads a line for each case](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md)
- [A tuple assert keeps CPython's warning, and selection refuses a test that ends with one](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md)
- [A worker loads each module once, and command hands each module once](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/a-worker-loads-each-module-once.md)
- [An error says its kind, and reporting takes eight ways in](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/an-error-says-its-kind-and-reporting-takes-four-ways-in.md)
- [An error stops only the work that depends on it](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/an-error-stops-only-the-work-that-depends-on-it.md)
- [An id spells a case by the name that binds it](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/an-id-spells-a-case-by-the-name-that-binds-it.md)
- [An interrupt puts back no more than a normal end does](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/an-interrupt-puts-back-no-more-than-a-normal-end-does.md)
- [An interrupt stops the run, and a second one exits at once](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md)
- [An interrupted run prints its count, and dies by the signal](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md)
- [An outcome and an error live in a crate that links no Python](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/an-outcome-and-an-error-live-in-a-crate-that-links-no-python.md)
- [Assertion's rewrite crosses each part whole, and only assertion opens it](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/assertions-rewrite-crosses-each-part-whole-and-only-assertion-opens-it.md)
- [bats tests the installed wheel from outside purba](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md)
- [Command hands reporting each line from before dispatch takes the module](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/command-hands-reporting-each-line-from-before-dispatch-takes-the-module.md)
- [Command lends one parse to selection and assertion](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/command-lends-one-parse-to-selection-and-assertion.md)
- [Each fact about a run is found once, by the part that sees it, and crosses as plain data](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/each-fact-is-found-once-by-the-part-that-sees-it.md)
- [Each part is a crate](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/each-part-is-a-crate.md)
- [Each test runs in a process of its own](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/each-test-runs-in-a-process-of-its-own.md)
- [Every crate lives under crates/](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/every-crate-lives-under-crates.md)
- [Every part of the skeleton is Rust, inside the extension module](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/every-part-of-the-skeleton-is-rust-inside-the-extension-module.md)
- [Execution calls a test by its function's name, and reporting prints the identity it is given](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/execution-calls-a-test-by-its-functions-name.md)
- [Execution refuses a fixture whose function yields](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/execution-refuses-a-fixture-whose-function-yields.md)
- [Execution refuses an async fixture until purba runs an async test](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md)
- [Fixtures undoes only a stock, even after a first interrupt](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md)
- [Fixtures undoes stocks in reverse order, and a stock's method that raises is a project error](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md)
- [Of the exceptions CPython ignores, only a thread's is a project error](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md)
- [Parsing hands on no tree that ruff recovered](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/parsing-hands-on-no-tree-that-ruff-recovered.md)
- [purba borrows from Simplified Technical English rather than adopting it](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md)
- [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md)
- [purba divides by responsibility and not by language](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md)
- [purba ends each child that the process of a case leaves alive](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md)
- [purba is always strict](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/purba-is-always-strict.md)
- [purba parses Python with ruff's parser](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/purba-parses-python-with-ruff.md)
- [purba picks a test by its name, and the tests of a run by one query](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md)
- [purba reads configuration from six levels, and the higher level overwrites the lower](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/purba-reads-configuration-from-six-levels.md)
- [purba runs inside the tester's interpreter](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/purba-runs-inside-the-testers-interpreter.md)
- [purba runs on Linux and macOS, and a Windows user runs it under WSL](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/purba-runs-on-linux-and-macos.md)
- [purba's public surface starts empty and has no plugin API](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/purbas-public-surface-starts-empty-and-has-no-plugin-api.md)
- [Reporting renders the exit code, and command returns it](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/reporting-renders-the-exit-code-and-command-returns-it.md)
- [Reporting writes each line as dispatch hands it the test](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/reporting-writes-each-line-as-dispatch-hands-it-the-test.md)
- [Architectural significance is declared, not detected](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/significance-is-declared-not-detected.md)
- [The crate carries an rlib](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/the-crate-carries-an-rlib.md)
- [The decision sentence is the winner, and Considered Options holds only what lost](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/the-decision-sentence-is-the-winner-and-considered-options-holds-only-what-lost.md)
- [The person owns the Decision Outcome](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/the-person-owns-the-decision-outcome.md)
- [The Rust/Python seam is a kit of pieces that a test imports and that fit together](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md)
- [The skeleton crosses the seam in execution, assertion and parsing](https://github.com/kalonji-tools/purba/blob/fd1475702284d8901dad50c971400c748ffe7edb/docs/decisions/the-skeleton-crosses-the-seam-in-execution-and-assertion.md)

</details>

<details><summary><a id="pass-1-coverage"></a>Coverage</summary>

**Records (step 3).**


- **Read:** `docs/agents/post-pass.md`; the body, its four edits and the three comments (the critique for its findings); the spec and the Resolved comment of #1558; the whole diff `99deeb05..fd147570`; the four commit messages and times; the runs and jobs of each pushed head.
- **First list (21):** the Decision Outcome of each. I read 17 in full, and skimmed four that do not bear on this change: liability, an outside contribution, the trait solver and the Python floor.
- **Second list (79):** the bold lead-in of each Decision Outcome. In full: the five edited records, and the Decision Outcome of the records of each part in Rust, of division by responsibility, of each fact found once, of a stock's reverse undo (L54-L90) and of an error that stops only its work (L39-L46).
- **Third list (384):** as J11 says.
- **Also read:** `AGENTS.md` (rules on records, commits and TDD), `.template.md` L45-L56, and `git grep` at `fd147570` for each changed form of words in every file, for "wait on" in `docs`, `CONTEXT.md`, `LANDSCAPE.md` and `AGENTS.md`, and for `coroutine` and `async fixture` in the records. No other file quotes the old words, or says that words wait on #1558.
- **Not measured:** I did not build the wheel of `fd147570` or run `bats`. `CI` at `fd147570` showed `Quality` and four `wheel ubuntu-latest` jobs green, with macOS still running. `Origin` was red, as before a sign-off. I did not probe a decorator that wraps its function with `functools.wraps`. I did not count the reach of each record.
- **Not judged:** the prose (step 4), the claims of the body and the spec (step 5), and the claims inside the records, which the reviewer judges ([a claim links what decides it, L94](https://github.com/kalonji-tools/purba/blob/fd147570/docs/decisions/a-claim-links-what-decides-it.md?plain=1#L94)).

**Prose (step 4).**


- **Read:** `docs/agents/post-pass.md`; the prose record in full; `.template.md` L1-L40; the Decision Outcome of the role record, the glossary record and the record of the minimum; the glossary entries for each term that the added lines use; the diff of the five records from `99deeb05` to `fd147570`; [the rating comment](https://github.com/kalonji-tools/purba/issues/1558#issuecomment-7751349626); `redteam.txt` L1-L40 and `rater1_scores.md` L54-L60 at `9a30fdfa`; `lib.rs` L544-L592 at the head; the prose part of the post passes on #1562, for the line between a breach and a judgement.
- **Ran at `fd147570`:** `mise run list:records -- --added 'docs/decisions/*.md'` (12 lines in 5 records); `mise run lint:records` (passes; 0 formal words); the lint's `check-prose` on each of the five records at the base and the head, for the passive count.
- **Not judged, by rule:** the fenced output on case record L106 and async record L52-L53. [The glossary, L261](https://github.com/kalonji-tools/purba/blob/fd147570/CONTEXT.md?plain=1#L261) puts a fenced block outside prose.
- **Not judged:** each sentence of a printed line that was already on `main`, such as the first five sentences of key record L65. I read them only for context. The line that the change removes from the stock record's Confirmation. The pull request body, the spec, the commit messages, the code and the tests. Steps 3 and 5 own the claims and the consistency between records.
- **Not checked by a command:** "one idea", "no part left out" and the sense of each word. No command decides these, so each result above is a reading.

**Claims (step 5).**


**What I opened:**

- The pull request body. Its three comments: the red run of step 1, the test critique, and the red run of step 3. The issue body of #1558, and the Resolved comment.
- At `99deeb05`: each record line that the body links (the-person-owns L28, a-change-is-specified L13, the five record spans of step 5). The record lines that the spec links (L34, L44, L49, L60, L75, L81-L82, L98-L110, L208). Each `lib.rs` span in the spec's Facts table.
- At `fd147570`: the diff of `crates/fixtures/src/lib.rs` and of `docs/decisions/` from `99deeb05`.
- At `c7d39797` and `e47d8f59`: the second runs of tests 9 and 26, and the test modules of step 3. The diff `c7d39797..e47d8f59`.
- At `9a30fdfa`, in `forms/both/run.py`: L779-L784, L865-L885, L2235-L2254, L2436-L2458, L2486-L2514 and L2990-L3006. In `run.py`: L2831-L2839, L3563-L3567 and L3618-L3622. Also all of `redteam.txt`, rater 1 L58, rater 2 L92, rater 3 L100, the score table of `README.md`, the methods of `App` in the port, and seed 4 in `seed.py`.
- At `bb38b4ed`: `run.py` L802-L810 and L826-L850, a grep for coroutine checks, and `RATER_PROMPT.md` L40.
- At `bfb1918a` (the head of #1565): `crates/config/src/lib.rs` L246-L272, and the state of the pull request.
- The comments of #1551 and #1554 that the spec links, for the picked lines only.
- GraphQL: the time the pull request was created, the times of the body edits, and the commit times.

**How I checked the counts and the diffs:**

- I counted `ok` and `not ok` in the text of each red run with `grep -c`: 41 and 7, then 4 and 6.
- I took each `-`/`+` pair of the two diffs and removed the new words from the `-` line with `sed`. Each pair was then the same. My matcher gave one false hit: it also removed ` at test_joined.py:10` from a yield line, but both sides carry those words.
- The Resolved score table matches the table in `README.md`. I checked the ties that it reports.

**What I did not measure:**

- I ran no probe of purba, and I did not build the head. The behaviour claims of the body rest on the two red runs and on the probes of the critique.
- I did not check each score against the rater files. I did not check the "(3 of 3)" counts, "rater 2 checked each number", or the findings on pytest and oxitest.
- I did not judge the claims of the test critique itself. The record leaves them to the reviewer.

**What I did not judge (steps 3 and 4):**

- The records and the prose.
- Two points for step 3: the record of a stock's undo at the head, L84, repeats the words of C3. The spec's "Done when" says "no record links this issue", but at the head five records link the Resolved comment of #1558.

</details>

Assisted-by: Claude:claude-opus-5-5
