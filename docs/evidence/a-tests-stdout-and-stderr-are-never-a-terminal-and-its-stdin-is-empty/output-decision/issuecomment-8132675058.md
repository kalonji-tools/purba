## Spec

**purba hides what a case wrote, unless the case counts against the run, CPython itself wrote in it, or `passed-output` is on.** The person decided it in [the answers of the grilling](https://github.com/kalonji-tools/purba/issues/1810#issuecomment-8132672204), and D1 to D12 below are its rows. Each purba line below is at `533e3822`, unless its link names another commit. No line of `crates/` changes, and [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds the text.

### 1. Three new records

[A new question gets a new record, L46](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L46), and no title on `main` answers these three (a judgement). `git ls-tree --name-only 533e3822 docs/decisions/ | grep -E 'wrote|terminal|stdin|stdout|output|capture|debug'` prints nothing. Each record has no command that checks it yet.

**"purba hides what a case wrote, unless the case counts against the run, CPython itself wrote in it, or `passed-output` is on"** holds D1 to D5, and D12. Area: execution, reporting, configuration.

- **A case counts against the run** when it failed, raised or was interrupted, or when it met a project error or an internal error, also under a pass.
- **`passed-output` changes no outcome, so each [level](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L53-L60) but code may set it:** `--passed-output`, `PURBA_PASSED_OUTPUT=1`, and `passed-output = true` in the project's, the user's and the system's file. The variable takes `1`, `0` or nothing, as `PURBA_IMPLICIT_ROOT` does.
- **Downside.**
  - A test that hangs shows nothing until it ends. A SIGKILL to purba loses its text.
  - At a second interrupt, purba writes the text before it dies. A write can block, so purba may not exit at once (a judgement).
  - A pass hides a warning that the test itself logs.
  - A child of the test that runs `echo … > /dev/stdout` empties the file that holds the text.
  - Each case costs about 0.2 ms, and each module 5.6 ms, mostly one import of `pdb` for the third record.

**"What a case wrote prints under its line, below `wrote:` and after six spaces"** holds D6 to D8. Area: reporting.

```text
test_reader.py::test_reads_an_amount raised: KeyError: 'cents'
    raised in read() at shop/reader.py:10
    wrote:
      reading row 8...
```

- **The text comes last**, after each other line of the case. purba adds a newline when the text ends without one.
- **Why a form below the top mean.** [A pick below the top mean on the first criterion says why, L79](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md?plain=1#L79). pytest scored 4.00 to 5.00, and this form 3.00 to 4.00, the best of purba's. The raters gave pytest the lead for the line of a failed assert and for the count of an ignored exception. Neither is about what a case wrote, so each has its own issue: [Does a failed assert say on which line of the file it stands?](https://github.com/kalonji-tools/purba/issues/1884) and [Does the end of a run say that CPython ignored an exception in a case that passed?](https://github.com/kalonji-tools/purba/issues/1885)
- **Downside.**
  - `wrote:` over an exception that CPython ignored makes a fault read as ordinary text. Each of the three raters said so.
  - Each case that shows its text takes one line more.
  - The prototype read the whole text to set it in: for 100 MB, purba grew to 211 MB.
  - An escape that moves the cursor up can still write over a line of purba (a judgement).

**"A test's stdout and stderr are never a terminal, and its stdin is empty, until it calls the debugger"** holds D9 to D11. Area: execution.

- **Downside.**
  - `input()` raises `EOFError`.
  - A test can still tell where purba runs: it can open `/dev/tty`, and read `COLUMNS` and `TERM`.
  - What a case writes after `breakpoint()` goes to the terminal, also under `purba … > file`, and purba holds none of it.
  - On CPython 3.13.13, [`breakpoint()` stops inside importlib](https://github.com/kalonji-tools/purba/issues/1877), with or without this record.

### 2. Lines of other records that change

| record | today | with this decision |
|---|---|---|
| [an interrupted run, L55](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md?plain=1#L55) | a second interrupt prints nothing more | it prints no line more, and purba writes the text of the case that runs before it dies |
| [the next test, L45](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md?plain=1#L45) | the same words | the same change |
| [a tuple assert, L39](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md?plain=1#L39), [an unexpected warning, L68](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case.md?plain=1#L68) | the warning shows on stderr | it shows on stdout, in the text of the load |
| [the glossary's words, L62](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/a-line-names-its-kind-in-the-glossarys-words.md?plain=1#L62), [a panic inside a test, L65](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/a-panic-inside-a-test-gives-that-test-an-internal-error.md?plain=1#L65) | the text of a panic goes to stderr | the text of a panic in a case goes with the text of that case, on stdout |
| [a line for each test, L44](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md?plain=1#L44) | names each line of stdout | also links the first two new records |

**Two lines wait for the build**, because they say what a test of today's tree checks: [the exceptions that CPython ignores, L44](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md?plain=1#L44) and [a case of each kind, L36](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md?plain=1#L36).

`CONTEXT.md` gains no term.

### 3. The facts that the person weighed

| fact | source |
|---|---|
| in six suites, 321 of 27,358 passing cases write, 910 lines in all, and rich writes 848 of them | [`passes-that-write/` at `42578a29`](https://github.com/kalonji-tools/purba/tree/42578a29/proto/1878/passes-that-write) |
| on `main`, seven of the scenarios' tests have another outcome in a terminal than in a pipe; with the decision, one has | [the findings of the prototype, part 3](https://github.com/kalonji-tools/purba/issues/1878#issuecomment-8131796873) |
| on `main`, a replay and `purba … > file` each wait at a debugger prompt that nobody sees | [`main.debugger.txt` L73, L99](https://github.com/kalonji-tools/purba/blob/42578a29/proto/1878/raw/3.12/main.debugger.txt#L73) |
| purba's own hooks can tell that CPython wrote, on 3.12.15, 3.13.13 and 3.14.4 | [`cpython-3.12.txt`](https://github.com/kalonji-tools/purba/blob/42578a29/proto/1878/raw/cpython-3.12.txt#L61-L96), [`3.13`](https://github.com/kalonji-tools/purba/blob/42578a29/proto/1878/raw/cpython-3.13.txt), [`3.14`](https://github.com/kalonji-tools/purba/blob/42578a29/proto/1878/raw/cpython-3.14.txt) |
| the text of `main` scored 2.00 on each file, before the line 3.00, and under it 3.67 to 4.33 | [`means.txt` of the first rating](https://github.com/kalonji-tools/purba/blob/18f9b98a/proto/1881/means.txt) |
| with `wrote:`, 3.00 to 4.00, and without it, 3.00 to 4.00 and above it on no file; `passed-output` 4.00, `success-output` 3.00, `show-output` 2.00 | [`means.txt` of the second](https://github.com/kalonji-tools/purba/blob/2c277edc/proto/1881-second/means.txt) |

### Disclosed

- **D12 goes against two records**, and part 2 changes both. The prototype [writes the text there](https://github.com/kalonji-tools/purba/blob/42578a29/proto/1878/raw/3.12/bare.hangs.txt#L56-L59). Without it, a test that takes the first Ctrl-C and goes on never shows its text. [The record of the next test, L29](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md?plain=1#L29) turned down a like form, because a write can block.
- **Two texts of a load have no line above them, so they print alone, with no `wrote:` and no spaces:** that of a load that passed and in which CPython wrote, and that of a load that an interrupt ended. No rating scored either.
- **No rating scored the line of a wrong `passed-output`.** The build writes it in the form of the lines of [`cases-at-once`](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md?plain=1#L60).
- **A skipped case hides what it wrote**, as a pass does, and `passed-output` shows it.
- **Both ratings used three raters of one model.** At least two of them had notes of the purba project in their context.
- **Not run:** macOS, a time limit, several cases at once, and a temp folder that is full.

> [Post pass 1 of #1889](https://github.com/kalonji-tools/purba/pull/1889#issuecomment-8133431648) found five breaches in this spec, after it posted. The new records or the body of the pull request hold the fix of each.
