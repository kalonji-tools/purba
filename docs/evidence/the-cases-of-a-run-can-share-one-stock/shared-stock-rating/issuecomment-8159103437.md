## Resolved

**The base of its own scores a little above the keyword on two criteria, and level on the other five. The words that say what to do score above the bare words on each fault where the two differ.** Rater 2 scored the two forms the same on every criterion. Beside the scores, the raters found that purba can blame an innocent case for a late change. The kit, the ports and the scores are on [`proto/1928-shared-stock-rating` at `1b31026d`](https://github.com/kalonji-tools/purba/tree/1b31026d/proto/1928). A round compares only with itself.

Each cell holds the mean, then the score of raters 1, 2 and 3 ([`means.py`](https://github.com/kalonji-tools/purba/blob/1b31026d/proto/1928/means.py)).

### The form, on the seven criteria

| criterion | `Shared`, a base of its own | `Samples` with `shared=True` | pytest | oxitest |
|---|---|---|---|---|
| **3, ease of use, which comes first** | 3.67 (4 3 4) | 3.00 (3 3 3) | 4.00 (4 4 4) | 3.00 (3 3 3) |
| 1, readability | 3.00 (3 3 3) | 3.00 (3 3 3) | 5.00 (5 5 5) | 4.00 (4 4 4) |
| 2, clarity | 4.00 (4 4 4) | 3.67 (3 4 4) | 4.00 (4 4 4) | 4.67 (4 5 5) |
| 4, complexity for the tester | 2.00 (2 2 2) | 2.00 (2 2 2) | 4.00 (4 4 4) | 3.00 (3 3 3) |
| 5, complexity of the implementation | 2.00 (2 2 2) | 2.00 (2 2 2) | 4.00 (4 4 4) | 3.00 (3 3 3) |
| 6, minimum working test | 3.00 (3 3 3) | 3.00 (3 3 3) | 5.00 (5 5 5) | 3.67 (3 4 4) |
| 7, fidelity | 4.67 (5 4 5) | 4.67 (5 4 5) | – | 5.00 (5 5 5) |

### The words, on criterion 8, "what the line tells"

The keyword with "and what to do" got the same score as the base with "and what to do" from each rater on each fault, so one column holds both.

| fault | what purba saw | and what to do | pytest | oxitest |
|---|---|---|---|---|
| 1, a test changes the server | 4.00 (4 4 4) | 5.00 (5 5 5) | 2.00 (2 2 2) | 2.00 (2 2 2) |
| 2, the change lands late | 3.00 (3 3 3) | 4.33 (4 5 4) | 1.67 (2 2 1) | 1.67 (2 2 1) |
| 3, a test ends the server | 3.00 (3 3 3) | 4.33 (4 4 5) | 2.00 (2 2 2) | 2.00 (2 2 2) |
| 4, a new server finds what the old one left | 3.67 (3 4 4) | 4.67 (4 5 5) | 1.33 (1 2 1) | 1.33 (1 2 1) |
| 5, the start returns the object | 3.33 (3 4 3) | 5.00 (5 5 5) | no fault | no fault |
| 6, the server takes a folder of one test | 3.33 (3 4 3) | 4.33 (4 5 4) | 4.00 (4 4 4) | 1.00 (1 1 1) |
| 7, a helper process that nobody ends | 3.33 (4 3 3) | 4.00 (4 4 4) | 1.00 (1 1 1) | 2.00 (2 2 2) |
| 8, the start raises: the control, one text in both | 5.00 (5 5 5) | 5.00 (5 5 5) | 4.33 (4 5 4) | 3.00 (3 3 3) |

### Strong and weak points

- **`Shared`:** all three raters say that `start` and `stop` tell what they do to a server.
- **`Samples` with `shared=True`:** raters 2 and 3 call `sample` and `discard` odd words for a server. Raters 1 and 2 say that the keyword reverses the rule of `Samples`, a new value for each case. **Raters 1 and 3 left `shared=True` out, and nothing told them.** A check shows the same: 5 passed, exit 0, and a server for each case ([`out.txt`](https://github.com/kalonji-tools/purba/blob/1b31026d/proto/1928/claims/keyword-left-out/out.txt)).
- **Both forms:** the server sits in the test file, above the first test, because on this build a test file cannot import a module beside it. [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637) settles that import. All three also name as a cost the `fingerprint` that a server with no state must have.
- **What purba saw:** it names the right test on faults 1 to 4. On fault 3 all three raters say that it reads like a fault of `fingerprint`.
- **And what to do:** each rater followed the advice of fault 1, and it worked. On fault 2, raters 2 and 3 say that the wait alone turns fault 2 into fault 1. Fault 7 names `python`, and neither the pid nor the command.
- **pytest and oxitest:** on faults 1 to 4 they show the test that suffers, and not the test that did it.

### What no score shows

- **purba names an innocent case.** A change that lands late is charged to the case just before, also when an earlier case made it. With a quick case between the two, purba says `let test_quick wait for the change`, and `test_adds_late` made the change ([the case](https://github.com/kalonji-tools/purba/blob/1b31026d/proto/1928/claims/blames-the-case-before/tests/test_web.py), [`out.txt`](https://github.com/kalonji-tools/purba/blob/1b31026d/proto/1928/claims/blames-the-case-before/out.txt)). The [code](https://github.com/kalonji-tools/purba/blob/1b31026d/crates/execution/src/hand.rs#L370-L390) runs only the case that was running when purba saw the change. It never runs the one that it names.
- **The same happens after a `restore` that did nothing.** The first error is right. A second one blames the case before ([`out.txt`](https://github.com/kalonji-tools/purba/blob/1b31026d/proto/1928/claims/blames-after-a-failed-restore/out.txt)).
- **A second run on what the first left is silent about it.** The word is still on disk, so the first fingerprint already holds it, and only the test that suffers fails ([`out.txt`](https://github.com/kalonji-tools/purba/blob/1b31026d/proto/1928/claims/kept-file-second-run/out.txt)).

### Sources

- The reports, word for word: [rater 1](https://github.com/kalonji-tools/purba/blob/1b31026d/proto/1928/ratings/rater1.md), [rater 2](https://github.com/kalonji-tools/purba/blob/1b31026d/proto/1928/ratings/rater2.md), [rater 3](https://github.com/kalonji-tools/purba/blob/1b31026d/proto/1928/ratings/rater3.md). [`KEY.txt`](https://github.com/kalonji-tools/purba/blob/1b31026d/proto/1928/KEY.txt) names their letters.
- [The prompt](https://github.com/kalonji-tools/purba/blob/1b31026d/proto/1928/RATER_PROMPT.md), [the ports](https://github.com/kalonji-tools/purba/tree/1b31026d/proto/1928/ports), [the rules](https://github.com/kalonji-tools/purba/tree/1b31026d/proto/1928/rules) and [the lines of each version before the raters ran](https://github.com/kalonji-tools/purba/tree/1b31026d/proto/1928/seeds).

### Limits

- The raters are one model with one prompt, and the prompt gave them the eight faults. The agent wrote the faults and knew the words.
- Each form has one port, and each came from its own context. They also differ in a few names and comments.
- The context of a rater loaded notes of the machine's owner, which say that purba is an active project. Rater 2 reports this, and that the notes named no preferred version.
- The rules sheets are wrong in two places, in the same way for both forms: a case that raised exits 4, not 1, and a case has no temporary directory of its own.

[Does purba let the cases of a run share one stock, such as a server?](https://github.com/kalonji-tools/purba/issues/1841) picks the form and the words with these scores, and decides whom purba names for a late change.

Assisted-by: Claude:claude-opus-5-6
