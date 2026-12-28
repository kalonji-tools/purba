## Findings

The rating is on [`proto/1895-prompt-rating` at `10a77ec3`](https://github.com/kalonji-tools/purba/tree/10a77ec3/proto/1896), and its [`README.md`](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/README.md?plain=1) says how it ran. Three new raters, each in a fresh context, ran each form in a real terminal on the same test files, and wrote one test file of their own ([the prompt](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/RATER_PROMPT.md?plain=1)). They scored criterion 8, "what the line tells".

Each screen is a real run on Linux with CPython 3.13.13. At the prompt, the forms of purba ran up to four cases at once. pytest 9.2.0 and oxitest 4.0.0 ran one.

### Scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`means.txt`](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/means.txt)). A round compares only with itself.

| at the prompt | `each stop` | `first stop` | pytest | oxitest |
|---|---|---|---|---|
| two stops in the code under test | 4.33 (4 4 5) | 3.67 (3 4 4) | 2.00 (2 2 2) | 2.67 (2 3 3) |
| five stops in a loop | 4.00 (4 4 4) | 4.33 (4 5 4) | 3.00 (3 3 3) | 2.33 (2 2 3) |
| the rater's own test file | 4.33 (4 4 5) | 3.00 (3 3 3) | 2.00 (2 2 2) | 2.67 (2 3 3) |

| a second Ctrl-C | mean |
|---|---|
| `count`, four cases at once | 5.00 (5 5 5) |
| `count`, one case at once | 4.67 (5 4 5) |
| `no count`, four cases at once | 4.00 (4 4 4) |
| `no count`, one case at once | 3.00 (3 3 3) |
| oxitest | 2.67 (2 3 3) |
| pytest | 2.00 (2 2 2) |

### What the raters found

**The line at each stop**

- **With `first stop`, a later stop can be of the same case or of the next one,** and the screen does not say which (3 of 3: [rater 1 L34](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater1.md?plain=1#L34), [rater 2 L38](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater2.md?plain=1#L38), [rater 3 L45](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater3.md?plain=1#L45)). Where the stop is in shared code, `pdb` names no test there ([rater 1 L32](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater1.md?plain=1#L32), [rater 2 L37](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater2.md?plain=1#L37), [rater 3 L44](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater3.md?plain=1#L44)).
- **`each stop` tells which case it is at each prompt,** also in shared code (3 of 3: [rater 1 L37](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater1.md?plain=1#L37), [rater 2 L24](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater2.md?plain=1#L24), [rater 3 L36](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater3.md?plain=1#L36)).
- **In a loop in the test itself, the repeated line is not needed,** because `pdb` names the test there (3 of 3: [rater 1 L40](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater1.md?plain=1#L40), [rater 2 L26](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater2.md?plain=1#L26), [rater 3 L39](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater3.md?plain=1#L39)). This is the one file where `first stop` scored higher.
- **With `each stop`, the order changes** (3 of 3: [rater 1 L39](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater1.md?plain=1#L39), [rater 2 L25](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater2.md?plain=1#L25), [rater 3 L37](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater3.md?plain=1#L37)). At the first stop, the line stands above what the test wrote. At a later stop, it stands below what the test wrote since the stop before.

**The count after a second Ctrl-C**

- **With no count, the screen does not say whether the list is complete** (3 of 3: [rater 1 L51](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater1.md?plain=1#L51), [rater 2 L59](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater2.md?plain=1#L59), [rater 3 L65](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater3.md?plain=1#L65)). With one case at once, nothing says that two tests never ran (3 of 3: [rater 1 L69](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater1.md?plain=1#L69), [rater 2 L63](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater2.md?plain=1#L63), [rater 3 L60](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater3.md?plain=1#L60)).
- **The count accounts for each test** (3 of 3: [rater 1 L59](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater1.md?plain=1#L59), [rater 2 L54](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater2.md?plain=1#L54), [rater 3 L55](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater3.md?plain=1#L55)). Each rater asks for the names of the unreached tests too, or notes that they are missing ([rater 1 L73](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater1.md?plain=1#L73), [rater 2 L73](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater2.md?plain=1#L73), [rater 3 L56](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater3.md?plain=1#L56)).

### A fault met on the way

**On CPython 3.13, the first `breakpoint()` of a case shows the statement after it.** Each rater saw it in both forms of purba ([rater 1 L80](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater1.md?plain=1#L80), [rater 2 L82](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater2.md?plain=1#L82), [rater 3 L84](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater3.md?plain=1#L84)). `main` does it too: [On CPython 3.13, the first `breakpoint()` of a case shows the statement after it](https://github.com/kalonji-tools/purba/issues/1898).

### Limits

- Two raters saw install paths that tell the two builds of purba apart ([rater 2 L80](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater2.md?plain=1#L80), [rater 3 L86](https://github.com/kalonji-tools/purba/blob/10a77ec3/proto/1896/ratings/rater3.md?plain=1#L86)). The paths do not say which build holds the fixes (a judgement).
- The screens print the names of the runners.
- Each rater read the screen as it stood at the end of a run, and saw no live terminal.
- The agent wrote the test files, and no real suite is ported.
- The three raters are one model with one prompt, so their agreement is not the agreement of three people.

## Answer

On 2026-12-28 the person confirmed both fixes:

- **Each `breakpoint()` names its case,** also a second one in the same case. It scored higher where cases stop in shared code, and lower in a loop.
- **A second Ctrl-C also prints the count.**

The order stays as it is: the line first at the first stop, and what the test wrote first at a later one. With what the test wrote first at the first stop too, the text could read as part of the line of a case above it (a judgement).
