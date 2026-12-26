## Resolved

"Each test loads its module" holds. Under it, each scenario but M gives the outcome that the module's code gives alone ([findings](https://github.com/kalonji-tools/purba/issues/1834#issuecomment-8097425220)). It costs one breach for each case of such a module, and about 175 ms a case when the load starts a server.

"Refuse the module" holds too, because no test of the module runs. On CPython 3.14, a module-level `multiprocessing.Lock()` is enough to refuse a module.

"Share" leaves three scenarios wrong: a test's change to the process reaches the next test, a test's `poll()` and `terminate()` of the process give wrong answers, and a test that ends the process breaks the next one.

M fails under each candidate: the port of a server that purba ended stays in `TIME-WAIT`, and a later bind with no `SO_REUSEADDR` fails.

Nothing is built. [Does purba see a process that a module's load leaves alive?](https://github.com/kalonji-tools/purba/issues/1784) now decides.

