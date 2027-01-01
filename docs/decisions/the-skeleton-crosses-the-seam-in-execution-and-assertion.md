# purba crosses the seam in execution, assertion, parsing, fixtures and kit

## Context and Problem Statement

[Every part of the skeleton is Rust, inside the extension module](every-part-of-the-skeleton-is-rust-inside-the-extension-module.md#decision-outcome), so the walking skeleton reaches Python only through PyO3.
[The landscape](../../LANDSCAPE.md#the-cross-cutting-concerns) names the Rust/Python seam a concern of execution, fixtures, kit, assertion and parsing.
Each part that reaches Python must say what crosses, and what stays in Python.

| fact | source |
|---|---|
| in a console script, `std::env::args()` starts with the interpreter's path, then the script's path | [issuecomment-6161936709.md L27, L35](../evidence/the-skeleton-crosses-the-seam-in-execution-and-assertion/rust-or-python-spec/issuecomment-6161936709.md) |
| `sys.argv` starts with the script's name | [the `sys` module](https://docs.python.org/3.14/library/sys.html#sys.argv) |
| `sys.stdout` is block-buffered when it is not interactive | [the `sys` module](https://docs.python.org/3.14/library/sys.html#sys.stdout) |
| pytest 9.1.1 reports as failed a test that raises `AssertionError` from `unittest`'s `assertEqual` | [issuecomment-6398220855.md L12, L17, L89-L93](../evidence/the-skeleton-crosses-the-seam-in-execution-and-assertion/failed-line-spec/issuecomment-6398220855.md) |
| the landscape names the Rust/Python seam a concern of parsing, execution, fixtures, kit and assertion | [`LANDSCAPE.md` L161 at `c6d93c01`](https://github.com/kalonji-tools/purba/blob/c6d93c01/LANDSCAPE.md?plain=1#L161) |

## Considered Options

- **Command reads `std::env::args()`.** Command must guess how many leading entries belong to the interpreter.
- **Execution finds the failed assert by the line number of the traceback.** A live traceback then reaches execution. Two asserts on one line are ambiguous.
- **Reporting writes each line through `sys.stdout`.** Reporting then crosses the seam for every line.
- **An `AssertionError` that no assert raised fails, with the error's text.** A failed line then names no assert. purba then counts a failure that no assert found.
- **A Python file watches the lines and branches of a case.** It would be the one part that is not Rust.

## Decision Outcome

**Reach:** `crates/**`

**Area:** the Rust/Python seam

**purba crosses the seam in execution, assertion, parsing, fixtures and kit.**
Each other part takes data.

| part | what crosses into Rust | what stays in Python |
|---|---|---|
| assertion | the module that assertion's load makes from the rewritten source, the index of the last marked assert that did not hold, or else of the last one that ran, and whether it held, whether each [expectation](../../CONTEXT.md#expectation) held, read in order and alone, the `repr` of each side of an expectation that did not hold, and the heading and each item line that a failed `all()` or `any()` shows, as text, the first assert, and the first `raises` or `warns` that a helper enters, before the first expectation or inside a reading, the first hook replaced before it, an `all()` of no item, a name of an expectation that holds an iterator, or the first input of an expectation that reads only inputs that no act can change, and the class of its value or of the number of its `approx`, the place and the words of the first number too far from an `approx`, each exception that a `with` of a test raised or swallowed, or that the raise of its cleanup replaced, each `raises` or `warns` that held, by its line, the first line that ran after one before the first expectation, the file and the folders of each spec that a finder of Python gives, whether Python lists a name as a standard module, and the name of a module that an import did not find | the module's namespace, the finders of `sys.meta_path` and each spec that they give |
| execution | whether the call returned or raised `AssertionError`, the type and message of each other exception, and the frame of the call's raise and of each raise of an expectation that a `with` swallowed, or that the swallowed raise of a cleanup replaced, and of each raise of a cleanup that replaced it, as text, and each line and branch that `sys.monitoring` hands execution, and the category, message, file and line of each warning that counts, as text, and the type and message of each exception that CPython ignores, the function that raised it, the file and line of each frame, and CPython's own message of it, as text, and the name of the coroutine of each task that a case leaves, and the file and line that started it, as text | the traceback, the frames that execution and assertion walk to find who called a function, the line of the test and the frame of a raise, and the locals of the test's frame that assertion reads for an iterator and for an input that no act can change, and the globals of that frame and the builtins that it reads for such an input, and the shared generator of `random` and its state, the `seed` and the `setstate` of `random`, the `seed` of numpy, a weak reference to each generator that the load leaves unseeded, a weak reference to each task that a call of the loop started, with the code of each frame that started it, each task that a check found pending, and each coroutine and step of an async generator that such a task was to await |
| fixtures | the name and kind of each parameter that `inspect.signature` reads, and the words of a refused input or of a fixture that raised, as text, and the pickles of the value and of the first fingerprint of a stock that [the cases of a run share](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) | each fixture and its value, in the process of the case, and such a stock, in a process of its own |
| kit | whether the condition of `skip_if` holds, the reason that `skip_if` set on a test, the file and line of each `use(…)`, the name of the class of a stock, and which base it takes or each fault of it, the text and notes of an exception, and the line of each `raises` and `warns`, the name of its type and its `match=`, and the text of the exception or of each warning that reached it, and the tolerance of an `approx`, and the events of the tool of a debugger | the function of `sys.settrace` while purba does its own work, the traceback of a raise, the arguments of its frames and the code of each function that handles a signal, by which the kit knows the raise of a signal handler, the number of an `approx`, the fixture and the keys and the values by position of a `use(…)`, the test, the class of a stock and the values that a case sets, which `use(…)`, `case(…)` and a base of a stock hand their part, the exception or the warning that `caught.value` keeps, in the processes that load the module and run the case |
| parsing | the text that the codec of a declared encoding gives, or the codec's error, as text | the codec |
| command, selection, query and reporting | nothing | |

- **Parsing hands the bytes of a module that declares an encoding other than UTF-8 to CPython's codec of that name.** It also hands the codec a module that declares an alias of UTF-8, such as `utf8`, and that Rust cannot decode. [Parsing decodes a module by its declaration, with CPython's codecs](parsing-decodes-a-module-by-its-declaration-with-cpythons-codecs.md#decision-outcome) and [Parsing refuses a byte that is not UTF-8 in a comment, as CPython 3.14.1 does](parsing-refuses-a-byte-that-is-not-utf-8-in-a-comment.md#decision-outcome) say when.
- **Command's entry `_main` copies `sys.argv` into a list of strings, and keeps no Python object.** Command takes the arguments as data, as [a concern is what no part can own](a-concern-is-what-no-part-can-own.md#decision-outcome) states.
- **Fixtures holds each fixture and its value in the process of the case,** as [the kit's record](the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#decision-outcome) allows for `use(…)`. Out of that process go only words. A stock that the cases of a run share is the exception, as the row of fixtures shows.
- **Assertion rewrites the expectation of `test_two` in `test_a.py` to `_purba_reads(1) and _purba_read(1, (1), (2))`.** The first call says whether this process reads the expectation. The second compares the two sides once by `==`, and records the index of the expectation and whether it held. When they did not, it records the `repr` of each side, as text. The first call also tells execution that a reading comes, and the second tells execution that the reading did not raise. Each time, execution takes the fingerprint of each stock.
- **Assertion marks each other assert: `assert x` becomes `assert _purba_ran(i, x)`.** The call tests the value once, records the index of the assert and whether it held, and gives back that `bool`. An assert in the place of an expectation inside a `raises` or a `warns` keeps the form of an expectation. It runs as the act.
- **The mark records an assert that runs before the first expectation outside the cleanup of a `with`, or inside a reading.** Execution refuses the case.
- **Assertion writes `; _purba_step(n)` after each simple statement of a test before its first expectation.** It wraps each item `m` of each `with` of a test as `_purba_with(n, m)`. `n` is the line of the statement. Each item of every other `with` of the module becomes `_purba_enters(n, m)`, which refuses a `raises` or a `warns`. The one statement of a `try` of one path also gains `; _purba_missed(i)` after its step. The call records that the statement did not raise.

  The step asks execution whether the case replaced a hook or the warning filters. The exit of a `raises` or a `warns` asks it too. The entry of each `with` and each reading ask about the filters alone. The exit of a `with` that is neither a `raises` nor a `warns` does the same.

  The wrap enters and leaves the manager. It keeps what the entry or the cleanup raised, and each raise that the cleanup swallowed. When the cleanup raises, the wrap also keeps the raise that left the body, and each raise of a cleanup that replaced it. It keeps the last line that the body reached, and the words that refuse an assert in the act that the raise ended.
- **Execution watches the lines and branches of a case through a callable of the extension module, which `sys.monitoring` calls.** No part needs a Python file, so [every part of the skeleton is Rust inside the extension module](every-part-of-the-skeleton-is-rust-inside-the-extension-module.md#decision-outcome) stays true.
- **A Python thread alive at the first expectation gives a [replay](../../CONTEXT.md#replay) for each later expectation.** [Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) says which process forks it.
- **Assertion's rewrite copies the text of each assert that it rewrites from the module that command lends it.** [A failed line quotes each expectation that did not hold, or else the last assert that did not hold, without its comments](a-failed-line-quotes-the-last-assert-that-did-not-hold-without-its-comments.md#decision-outcome) says which asserts a failed case quotes.
- **Reporting writes to Rust's stdout.**

[A loaded module joins sys.modules before its body runs](a-loaded-module-joins-sys-modules-under-its-files-name.md#decision-outcome) holds where assertion's load puts the module.
[The Rust/Python seam is a kit of pieces that a test imports and that fit together](the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#decision-outcome) holds the design in depth of the seam.

**Downside:**

- **A test whose call raises `AssertionError` with no marked assert has the outcome `raised`, where pytest reports a failure.** `unittest`'s `assertEqual` is one. A run of only such a test exits 4. A raise of the entry or the cleanup of a `with` gives `failed` instead. A piece that fails raises from its cleanup.

## Confirmation

`mise run test:rust` checks that assertion rewrites the assert of `test_two` in `test_a.py` to `_purba_reads(1) and _purba_read(1, (1), (2))`.
It checks that a module whose tests the rewrite is not given keeps a mark on each assert, `assert _purba_ran(1, 1 == 2)` for that one.
It also checks that the rewrite gives the text of each assert at its index.

It checks that assertion's load runs the rewritten text as a module that holds `_purba_ran`.
It checks that assertion's loaded module gives the text of the last assert that ran in one call, when each one held.
It checks that an assert tests its value once.
It checks that a call to `_purba_ran` with an index that names no assert raises `IndexError`.

It checks that the asserts at a test's end become its expectations, and that each later line keeps its number.
It checks that an expectation after a `;` still parses.
It checks that the first expectation of a case reads each later one alone, and each one in order.
It checks that a Python thread alive at the first expectation leaves the case with no fork.
It checks that a fork that the operating system refuses is kept, and that each expectation is still read in order.

`mise run test:rust` also checks the outcome that execution makes: passed, failed, or the project error of a case with no expectation.
It checks that `AssertionError` gives the outcome `raised` when no assert ran.
It checks that execution refuses an assert before the first expectation, whatever the case does after it.
It checks that the rewrite writes a step after each simple statement of a test before its first expectation.
It checks that the rewrite wraps each item of each `with` of a test.

`mise run test:wheel` checks that `_main` hands command the arguments of the console script.
It checks that a thread alive at the first expectation gives a replay for each later expectation.

[Parsing decodes a module by its declaration, with CPython's codecs](parsing-decodes-a-module-by-its-declaration-with-cpythons-codecs.md#confirmation) and [Parsing refuses a byte that is not UTF-8 in a comment, as CPython 3.14.1 does](parsing-refuses-a-byte-that-is-not-utf-8-in-a-comment.md#confirmation) name what checks parsing's row.
[A test with no `case(…)` names the fixture of each input](a-test-names-the-fixture-of-each-input.md#confirmation) and [A failure's kind is what the part that first sees it observes](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#confirmation) name what checks fixtures' row.
[The Rust/Python seam is a kit of pieces that a test imports and that fit together](the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#confirmation), [A test expects a raise by raises and a warning by warns](a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md#confirmation), [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#confirmation) and [A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#confirmation) name what checks kit's row.
[A concern is what no part can own](a-concern-is-what-no-part-can-own.md#confirmation) names what checks the row of command, selection, query and reporting.

`mise run test:rust` also checks that kit reads the reason that `skip_if` set on a test whose condition held.
It checks that kit reads the text and the notes of an exception.

## Evidence

- **[rust-or-python-spec](../evidence/the-skeleton-crosses-the-seam-in-execution-and-assertion/rust-or-python-spec/).** The agent's spec on [Where does each part of the walking skeleton live, Rust or Python?](https://github.com/kalonji-tools/purba/issues/536), as it read on 2026-10-14. It puts each part of the skeleton in Rust, inside the one extension module. A prototype ran the design, and ran a command executable beside it.
- **[failed-line-spec](../evidence/the-skeleton-crosses-the-seam-in-execution-and-assertion/failed-line-spec/).** The agent's spec on [A failed line can quote an assert that passed](https://github.com/kalonji-tools/purba/issues/627), as it read on 2026-10-25. It reads each item against `main` at `8ac69c9`, and runs the change and its tests on that tree. It weighs two answers for an `AssertionError` that no assert raised. The person chose an error.
