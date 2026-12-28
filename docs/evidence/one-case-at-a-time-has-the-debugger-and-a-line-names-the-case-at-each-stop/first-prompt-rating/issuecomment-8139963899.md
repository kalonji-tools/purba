## Findings

The rating is on [`proto/1895-prompt-rating` at `6503b6f6`](https://github.com/kalonji-tools/purba/tree/6503b6f6/proto/1895), and its [`README.md`](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/README.md) says how it ran. Three raters, each in a fresh context, ran each form in a real terminal on the same test files, and wrote one test file of their own ([the prompt](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/RATER_PROMPT.md)). They scored criterion 8, "what the line tells": what happens now, which case it happens to, and what the tester can do next.

Each screen is a real run on Linux with CPython 3.13.13. At the prompt, the forms of purba ran up to four cases at once. pytest 9.2.0 and oxitest 4.0.0 ran one.

### Scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`means.txt`](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/means.txt)). A round compares only with itself.

| at the prompt | `in the debugger` | `has the terminal` | `stops` | no line | pytest | oxitest |
|---|---|---|---|---|---|---|
| price: two cases of one test stop | 5.00 (5 5 5) | 4.00 (4 4 4) | 4.00 (4 4 4) | 1.67 (1 2 2) | 2.00 (2 2 2) | 1.33 (1 2 1) |
| order: two tests stop, two others end | 5.00 (5 5 5) | 4.00 (4 4 4) | 4.00 (4 4 4) | 3.00 (3 3 3) | 3.00 (3 3 3) | 2.33 (2 3 2) |
| stock: one test stops while others run | 4.33 (4 4 5) | 4.00 (4 4 4) | 3.33 (3 3 4) | 3.00 (3 3 3) | 3.00 (3 3 3) | 2.33 (2 3 2) |
| the rater's own test file | 4.67 (5 4 5) | 4.00 (4 4 4) | 3.00 (3 3 3) | 1.33 (2 1 1) | 2.00 (2 2 2) | 2.67 (3 3 2) |

| a second Ctrl-C | mean |
|---|---|
| the line of each case that started, four cases at once | 4.33 (5 4 4) |
| the same, one case at once | 3.67 (4 3 4) |
| oxitest | 3.33 (3 4 3) |
| only the text of the running case, as the records say today | 2.00 (2 2 2) |
| pytest | 2.00 (2 2 2) |

### What the raters found

**The words of the line**

- **`in the debugger`** gives the case and its state in plain words ([rater 1 L35](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater1.md?plain=1#L35)). Two raters looked for a second meaning and found none ([rater 2 L25](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater2.md?plain=1#L25), [rater 3 L36](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater3.md?plain=1#L36)).
- **`stops`** can also mean "has ended" (3 of 3: [rater 1 L55](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater1.md?plain=1#L55), [rater 2 L42](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater2.md?plain=1#L42), [rater 3 L41](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater3.md?plain=1#L41)). It stands where `passed` and `failed` stand.
- **`has the terminal`** has two meanings too, and does not say why the case has it (3 of 3: [rater 1 L31-L32](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater1.md?plain=1#L31-L32), [rater 2 L47](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater2.md?plain=1#L47), [rater 3 L32](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater3.md?plain=1#L32)).
- **With no line,** nothing tells two cases of one test apart, and a breakpoint in the code under test names no test (3 of 3: [rater 1 L48-L50](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater1.md?plain=1#L48-L50), [rater 2 L31-L32](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater2.md?plain=1#L31-L32), [rater 3 L46-L47](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater3.md?plain=1#L46-L47)).

**A second Ctrl-C**

- **The text alone never names the test that hung** (3 of 3: [rater 1 L69](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater1.md?plain=1#L69), [rater 2 L77](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater2.md?plain=1#L77), [rater 3 L68](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater3.md?plain=1#L68)).

**What the forms still lack**

- **A second stop of the same case gets no line** (2 of 3: [rater 2 L26](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater2.md?plain=1#L26), [rater 3 L37](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater3.md?plain=1#L37)).
- **No count prints after a second Ctrl-C** (3 of 3: [rater 1 L60](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater1.md?plain=1#L60), [rater 2 L60](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater2.md?plain=1#L60), [rater 3 L64](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater3.md?plain=1#L64)). With one case at once, a rater could not tell whether the later tests ran ([rater 3 L79](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater3.md?plain=1#L79)).
- **The line of a case that ended can wait behind another prompt,** and nothing says so (2 of 3: [rater 1 L88](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater1.md?plain=1#L88), [rater 2 L56](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater2.md?plain=1#L56)).

### Limits

- Raters 2 and 3 say that their context held notes of the purba project ([rater 2 L84](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater2.md?plain=1#L84), [rater 3 L90](https://github.com/kalonji-tools/purba/blob/6503b6f6/proto/1895/ratings/rater3.md?plain=1#L90)). The index of those notes names no form of this rating.
- The screens print the names of the runners, and `test_price.py` imports pytest or oxitest where they run it.
- Each rater read the screen as it stood at the end of a run, and saw no live terminal.
- The agent wrote the test files, and no real suite is ported.
- The three raters are one model with one prompt, so their agreement is not the agreement of three people.

## Answer

`in the debugger` scored first on each test file. The line of each case that started scored above the text alone, with one case at once and with four.

On 2026-12-28 the person picked:

- **The words are `in the debugger`.**
- **Each `breakpoint()` names its case,** also a second one in the same case. This is a candidate until it is rated.
- **A second Ctrl-C also prints the count.** This is a candidate until it is rated.
