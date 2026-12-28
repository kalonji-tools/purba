## Findings of the prototype

The four answers agreed on 2026-12-28 hold in a real terminal. The prototype is [`proto/1808-prompt-turns` at `90e58752`](https://github.com/kalonji-tools/purba/tree/90e58752/proto/1808), and its [`README.md`](https://github.com/kalonji-tools/purba/blob/90e58752/proto/1808/README.md) says how it runs. [`probe.py`](https://github.com/kalonji-tools/purba/blob/90e58752/proto/1808/probe.py) typed the keys of 19 scenarios, 4 times each, on Linux with CPython 3.13.13, on a wheel of `9afe1174`.

### What was agreed, and what the screen shows

- **A second breakpoint waits its turn, and the other cases run on.** Their lines wait while a case has the prompt, and print before the next prompt ([`run-1.txt` L45-L67](https://github.com/kalonji-tools/purba/blob/90e58752/proto/1808/raw/run-1.txt#L45-L67)).
- **A line above the prompt names the case.** Two cases of one test show the same place in the code, and only this line tells them apart ([L93-L109](https://github.com/kalonji-tools/purba/blob/90e58752/proto/1808/raw/run-1.txt#L93-L109)).
- **After a second Ctrl-C, each case that started gets its line, in the order of the tests** ([L129-L152](https://github.com/kalonji-tools/purba/blob/90e58752/proto/1808/raw/run-1.txt#L129-L152)). A case that still ran is `interrupted`, a case that ended keeps its outcome, and what it wrote prints as after any run. No count prints.
- **One case at once follows the same rules** ([L154-L161](https://github.com/kalonji-tools/purba/blob/90e58752/proto/1808/raw/run-1.txt#L154-L161)).

```text
test_turns.py::test_first stops
> test_turns.py(12)test_first()
-> assert name == "first"
(Pdb) c
test_turns.py::test_first passed
test_turns.py::test_fails failed
    …
test_turns.py::test_second stops
> test_turns.py(25)test_second()
```

### What the prototype showed beyond that

- **purba ends 0.00 to 0.02 s after the second Ctrl-C,** also when 60 failures of 10 kB each wait for their line. When nobody reads its stdout, an alarm ends it after 1 s ([L291-L323](https://github.com/kalonji-tools/purba/blob/90e58752/proto/1808/raw/run-1.txt#L291-L323)). So a second interrupt no longer waits on a write without end.
- **When a case leaves the prompt, any case that waits can get it next.** So the order of two prompts can change from run to run. The outcomes still print in the order of the tests.
- **A first Ctrl-C at the prompt stops the other cases, and the debugger stays until the tester leaves it** ([L163-L179](https://github.com/kalonji-tools/purba/blob/90e58752/proto/1808/raw/run-1.txt#L163-L179)).
- **With no terminal, `breakpoint()` raises `BdbQuit`,** and the case prints what `pdb` wrote ([L218-L236](https://github.com/kalonji-tools/purba/blob/90e58752/proto/1808/raw/run-1.txt#L218-L236)).
- **A breakpoint in the load of a module gets no line,** because no case runs yet ([L280-L289](https://github.com/kalonji-tools/purba/blob/90e58752/proto/1808/raw/run-1.txt#L280-L289)).

### Two faults met on the way

- **A second Ctrl-C at the prompt can leave the terminal with its echo off.** `main` does it too: [A second Ctrl-C at the prompt of `pdb` can leave the terminal showing nothing that is typed](https://github.com/kalonji-tools/purba/issues/1894). The prototype puts the terminal back.
- **A Ctrl-C right after a key at the prompt can wait until the next Enter.** Python does it with no purba, in 3 of 30 runs. `main` did in 9 of 30, and the prototype in 15 of 30. With 0.3 s after the key, `main` did in 0 of 30 ([`held_ctrl_c.txt`](https://github.com/kalonji-tools/purba/blob/90e58752/proto/1808/raw/held_ctrl_c.txt)). Nobody looked for why the counts differ.

### Not measured

- macOS, and CPython 3.12 and 3.14.
- A time limit while a case has the prompt, or waits for it. [How long may a test run, who sets the limit, and what does purba print and undo when it stops a test?](https://github.com/kalonji-tools/purba/issues/1822) decides that.

### What is left

[How do raters who know nothing of the design score the line that names the case at the prompt of the debugger, and the lines that a second Ctrl-C prints?](https://github.com/kalonji-tools/purba/issues/1895) scores the words of the line, and the screen of a second Ctrl-C. Then the person picks, and the spec follows.
