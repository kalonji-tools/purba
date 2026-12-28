## The answers of the grilling

The person answered five rounds on 2026-12-27 and a sixth on 2026-12-28, with "agree" or "yes" to each question. Rounds 1 and 2 picked candidates, and [Do the candidates for what a test writes and reads hold?](https://github.com/kalonji-tools/purba/issues/1878#issuecomment-8131798873) built them. Round 3 decided what the prototype left open. Rounds 4 and 5 picked the form and the name, after [a first blind rating](https://github.com/kalonji-tools/purba/issues/1881#issuecomment-8132297498) and [a second one](https://github.com/kalonji-tools/purba/issues/1883#issuecomment-8132563127). Round 6 decided D12, and three points that the draft of the spec left open.

**What shows**

| | the decision | weighed and not chosen |
|---|---|---|
| D1 | purba shows what a case wrote when the case counts against the run: it failed, raised or was interrupted, or it met a project error, also under a pass. A pass and a known failure show nothing. | as on `main`, the text of each case: the raters scored it lowest of purba's forms; the text of everything but a pass: a known failure then prints on each run |
| D2 | A pass in which CPython itself wrote a warning or an exception that it ignores shows its whole text. | hide it too: three records promise that text; show only CPython's part: it needs a second place to hold it |
| D3 | What a module prints as it loads shows when the load fails, or when CPython itself wrote in it. | as on `main`, always |
| D4 | One dial, `passed-output`, off by default, also shows the text of a case that purba would hide. | no way to see it; the names `success-output`, `show-output`, `show-passed` and `print-passes` |
| D5 | A test that hangs shows its text when it ends, by an interrupt or by the time limit. A SIGKILL to purba loses it. | live, when one case runs at a time; the guard of [the SIGKILL of purba](https://github.com/kalonji-tools/purba/issues/1821) prints it, against its own D7 |

**How it shows**

| | the decision | weighed and not chosen |
|---|---|---|
| D6 | The text sits under the line of its case, below a line `wrote:`, after six spaces. | `bare`: before the line, where it reads as the text of the case above; `indented`: under the line, with no heading |
| D7 | What follows a `\r` is set in too, and a colour that the test left on ends with its text. | the bytes as they are: a test's `\r` can print a line of a test that does not exist |
| D8 | One `wrote:` stands over the whole text, CPython's part too. | a heading of its own for CPython's part |

**What a test reads**

| | the decision | weighed and not chosen |
|---|---|---|
| D9 | A test's stdout and stderr are never a terminal, wherever purba runs. | whatever purba has, as on `main` |
| D10 | A test's stdin is always empty. | whatever purba has, as on `main` |
| D11 | `breakpoint()` and `pdb.set_trace()` give the case its terminal back, until the case ends. A replay does not stop there. | refuse the call; leave it alone, as on `main` |

**At a second interrupt**

| | the decision | weighed and not chosen |
|---|---|---|
| D12 | purba writes the text of the case that runs, and then dies. | print nothing, as two records say: the text of a test that takes the first Ctrl-C and goes on is then lost |

The person also read these beside the rounds, and changed none of them:

- purba holds stdout and stderr together, in their order, and prints both on stdout.
- purba adds a newline after text that ends without one.
- An interrupt that lands in a load shows what the module wrote, alone, since no line of a case exists.
- What purba reads again, in a replay or in an expectation that it reads alone, prints nothing.
- The text of a panic of purba in a case goes with the text of that case, so it moves from stderr to stdout.
- The text of a load that passed, and in which CPython wrote, prints alone, with no `wrote:`.
- A skipped case hides what it wrote, as a pass does.
- No code beside a test sets `passed-output`.

**The second question of the ticket: does the answer change what purba does with more than one case at once?** Yes. purba holds the text of each case with one case at once too, so the count of cases changes nothing. [What does the tester see of what tests write while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1808) still decides `breakpoint()` with several cases at once.
