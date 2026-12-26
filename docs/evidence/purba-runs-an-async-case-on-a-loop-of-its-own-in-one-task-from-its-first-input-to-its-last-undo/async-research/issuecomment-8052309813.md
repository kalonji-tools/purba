## Answer

Every runner gives an async test an event loop, but the runners split on the task. anyio's pytest plugin, and oxitest after its third amendment, run a fixture's setup, the test and the fixture's undo in one task. pytest-asyncio and `unittest.IsolatedAsyncioTestCase` run each phase in a new task and share only a copied `contextvars.Context`. pytest-trio gives each fixture a task of its own. Every runner read here cancels what the test left pending. In the probe, only anyio and pytest-trio failed a test whose stray task raised. Only Twisted trial names the leftovers on the test's line. For purba, a loop per case fits a process for each test. A loop that the zygote holds survives a fork as a copy: it keeps the zygote's pending task, and it shares the zygote's epoll instance. A fork inside a running loop leaves the child with no running loop.

Probes ran on Linux 7.3.9 on 2026-12-25, on uv CPython 3.13.13 and 3.14.4 (abiflags `''`) and mise CPython 3.14.7 (abiflags `'t'`). The pytest probe used pytest 9.1.1, pytest-asyncio 1.5.0, anyio 4.16.0, trio 0.35.0 and pytest-trio 0.8.0 on 3.13.13. Every judgement of my own says "judgement".

### Which loop runs a test

| runner | loop | how long it lives |
|---|---|---|
| pytest-asyncio 1.5.0 | one `asyncio.Runner` per loop scope, as a fixture `_<scope>_scoped_runner` ([plugin.py L1045-L1090](https://github.com/pytest-dev/pytest-asyncio/blob/0c7805eb/pytest_asyncio/plugin.py#L1045-L1090)) | a test: `function` by default, or `class`…`session` ([configuration.rst L15](https://github.com/pytest-dev/pytest-asyncio/blob/0c7805eb/docs/reference/configuration.rst?plain=1#L15)). A fixture: its own `scope` while `asyncio_default_fixture_loop_scope` is unset, which "will default to `function`" later ([L9](https://github.com/pytest-dev/pytest-asyncio/blob/0c7805eb/docs/reference/configuration.rst?plain=1#L9)) |
| anyio 4.16.0 plugin | one `TestRunner` with leases ([pytest_plugin.py L57-L84](https://github.com/agronholm/anyio/blob/0ddd02d6/src/anyio/pytest_plugin.py#L57-L84)) | from the first async test or fixture until the last lease ends. A test, unless an async fixture wider than `function` holds it ([testing.rst L194-L199](https://github.com/agronholm/anyio/blob/0ddd02d6/docs/testing.rst?plain=1#L194-L199)) |
| pytest-trio 0.8.0 | one `trio.run` per test ([plugin.py L348](https://github.com/python-trio/pytest-trio/blob/250ec45f/pytest_trio/plugin.py#L348)) | a test. A Trio fixture "must be test scoped" ([reference.rst L102-L106](https://github.com/python-trio/pytest-trio/blob/250ec45f/docs/source/reference.rst?plain=1#L102-L106)) |
| `IsolatedAsyncioTestCase` (CPython 3.14.11) | one `asyncio.Runner(debug=True)` per test method ([async_case.py L135-L149](https://github.com/python/cpython/blob/28de0e37/Lib/unittest/async_case.py#L135-L149)) | a test ([unittest.rst L1675-L1682](https://github.com/python/cpython/blob/28de0e37/Doc/library/unittest.rst?plain=1#L1675-L1682)) |
| Django 6.1.4 | `async_to_sync` wraps an `async def` test ([testcases.py L351-L353](https://github.com/django/django/blob/839abf00/django/test/testcases.py#L351-L353)); asgiref 3.14.0 calls `asyncio.run` in a new one-worker thread ([sync.py L387-L391](https://github.com/django/asgiref/blob/27e20966/asgiref/sync.py#L387-L391)) | a test ("their own event loop", [tools.txt L1996-L1998](https://github.com/django/django/blob/839abf00/docs/topics/testing/tools.txt#L1996-L1998)) |
| Twisted trial 26.10.0 | the global reactor ([_asynctest.py L297-L316](https://github.com/twisted/twisted/blob/6d7dfb06/src/twisted/trial/_asynctest.py#L297-L316)) | the process |
| oxitest (archived, `731c2b3f`) | a loop per test; the shared session loop for a fixture wider than `function` ([use-async-tests.md L22-L23](https://github.com/kalonji-tools/oxitest/blob/731c2b3f/docs/user/how-to/use-async-tests.md?plain=1#L22-L23)) | a test, or the session |

### Which task runs the test and each fixture

`asyncio.Runner.run` makes a new task on each call ([runners.py L110](https://github.com/python/cpython/blob/28de0e37/Lib/asyncio/runners.py#L110)). So a runner that calls it once per phase gets one task per phase.

| runner | test | setup of a fixture | undo of a fixture | measured setup / test / undo |
|---|---|---|---|---|
| pytest-asyncio | `runner.run` ([L902-L917](https://github.com/pytest-dev/pytest-asyncio/blob/0c7805eb/pytest_asyncio/plugin.py#L902-L917)) | `runner.run` ([L414](https://github.com/pytest-dev/pytest-asyncio/blob/0c7805eb/pytest_asyncio/plugin.py#L414)) | `runner.run` ([L431](https://github.com/pytest-dev/pytest-asyncio/blob/0c7805eb/pytest_asyncio/plugin.py#L431)) | Task-1 / Task-2 / Task-3, one loop |
| anyio | one runner task reads each coroutine from a stream ([_asyncio.py L2459-L2504](https://github.com/agronholm/anyio/blob/0ddd02d6/src/anyio/_backends/_asyncio.py#L2459-L2504)) | the runner task | the runner task ([L2506-L2527](https://github.com/agronholm/anyio/blob/0ddd02d6/src/anyio/_backends/_asyncio.py#L2506-L2527)) | Task-15 / Task-15 / Task-15 |
| pytest-trio | a task in one nursery ([L407-L411](https://github.com/python-trio/pytest-trio/blob/250ec45f/pytest_trio/plugin.py#L407-L411)) | the fixture's own task | the same task as its setup ([L294-L320](https://github.com/python-trio/pytest-trio/blob/250ec45f/pytest_trio/plugin.py#L294-L320)) | `<fixture 'fx'>` / `<test 'test_task'>` / `<fixture 'fx'>` |
| `IsolatedAsyncioTestCase` | `Runner.run` per phase ([L117-L133](https://github.com/python/cpython/blob/28de0e37/Lib/unittest/async_case.py#L117-L133)) | `asyncSetUp`: a new task | `asyncTearDown` and each async cleanup: new tasks | Task-1 / Task-2 / Task-3, cleanup Task-4 |
| Django | one task in `asyncio.run` | no async fixture: `setUp` is sync, and `SimpleTestCase` subclasses `unittest.TestCase` ([L196](https://github.com/django/django/blob/839abf00/django/test/testcases.py#L196)) | — | unprobed |

Three runners share one Context across tasks instead: pytest-asyncio copies the fixture's changes back ([L481-L510](https://github.com/pytest-dev/pytest-asyncio/blob/0c7805eb/pytest_asyncio/plugin.py#L481-L510)), `IsolatedAsyncioTestCase` passes `self._asyncioTestContext` ([L42](https://github.com/python/cpython/blob/28de0e37/Lib/unittest/async_case.py#L42)), and pytest-trio sets one Context on every task ([L204-L216](https://github.com/python-trio/pytest-trio/blob/250ec45f/pytest_trio/plugin.py#L204-L216)). The class comment of `IsolatedAsyncioTestCase` still describes one long-running task ([L15-L26](https://github.com/python/cpython/blob/28de0e37/Lib/unittest/async_case.py#L15-L26)). Commit [`9523c0d8`](https://github.com/python/cpython/commit/9523c0d84f) (bpo-46994, 2022-03-14) replaced that task with one Context.

A shared Context does not give one task. In a probe, `asyncSetUp` entered `asyncio.timeout(0.05)` through `enterAsyncContext`. The test body then slept 0.30 s on 3.13.13 and on 3.14.4, and passed. Judgement: the timeout cancels the task that entered it, and that task had already ended. An anyio `CancelScope` raises instead: `Attempted to exit cancel scope in a different task than it was entered in` ([pytest-dev/pytest-asyncio#1191](https://github.com/pytest-dev/pytest-asyncio/issues/1191), open).

### How a tester picks the loop and backend

| runner | loop and scope | backend |
|---|---|---|
| pytest-asyncio | `loop_scope=` on the mark and the fixture; two ini options | asyncio only. The hook `pytest_asyncio_loop_factories` (1.4.0) names factories, such as `uvloop.new_event_loop` ([uvloop.rst L5-L15](https://github.com/pytest-dev/pytest-asyncio/blob/0c7805eb/docs/how-to-guides/uvloop.rst?plain=1#L5-L15)) |
| anyio | a fixture wider than `function` keeps the runner | the `anyio_backend` fixture: `"asyncio"`, `"trio"`, or `("asyncio", {"use_uvloop": True})` ([_asyncio.py L2396-L2413](https://github.com/agronholm/anyio/blob/0ddd02d6/src/anyio/_backends/_asyncio.py#L2396-L2413)). By default each test runs on each available backend |
| pytest-trio | none: test scope only | `trio_run = trio` or `qtrio` ([L519-L534](https://github.com/python-trio/pytest-trio/blob/250ec45f/pytest_trio/plugin.py#L519-L534)) |
| `IsolatedAsyncioTestCase` | none | the class attribute `loop_factory`, new in 3.13 ([unittest.rst L1630-L1636](https://github.com/python/cpython/blob/28de0e37/Doc/library/unittest.rst?plain=1#L1630-L1636)) |
| Django | none | no knob: asgiref passes no `loop_factory`, so only the asyncio policy picks |
| trial | the reactor | `--reactor` ([trial.py L456](https://github.com/twisted/twisted/blob/6d7dfb06/src/twisted/scripts/trial.py#L456)), such as `asyncio` |

The asyncio policy system is deprecated in 3.14 and goes in 3.16. After that, "an explicit *loop_factory* is needed" ([asyncio-runner.rst L79-L83](https://github.com/python/cpython/blob/28de0e37/Doc/library/asyncio-runner.rst?plain=1#L79-L83)).

### A task the test did not await

The pytest probe ran one test that left a pending task, and one whose stray task raised before the test ended.

| runner | a pending task at the end | a stray task that raised |
|---|---|---|
| pytest-asyncio | cancelled when its loop scope ends, since 1.1.0 ([pytest-dev/pytest-asyncio#200](https://github.com/pytest-dev/pytest-asyncio/issues/200)). With `loop_scope="module"`, the probe's task from one test ran during the next test | logged `Task exception was never retrieved`; the test PASSED |
| anyio | cancelled as the runner closes | the loop's exception handler keeps it, and the plugin raises it after the test ([L2440-L2457](https://github.com/agronholm/anyio/blob/0ddd02d6/src/anyio/_backends/_asyncio.py#L2440-L2457), [L2567](https://github.com/agronholm/anyio/blob/0ddd02d6/src/anyio/_backends/_asyncio.py#L2567)); the test FAILED |
| pytest-trio | no bare task exists. The `nursery` fixture cancels its tasks after the test ([reference.rst L319-L341](https://github.com/python-trio/pytest-trio/blob/250ec45f/docs/source/reference.rst?plain=1#L319-L341)) | the crash cancels the test; the test FAILED |
| `IsolatedAsyncioTestCase` | "all the tasks in the event loop are cancelled" ([L1681-L1682](https://github.com/python/cpython/blob/28de0e37/Doc/library/unittest.rst?plain=1#L1681-L1682)); the probe's test passed | unprobed |
| Django | `asyncio.run` cancels each task left ([runners.py L208-L226](https://github.com/python/cpython/blob/28de0e37/Lib/asyncio/runners.py#L208-L226)); unprobed | unprobed |
| trial | cancels each pending `DelayedCall`, and the test gets `DirtyReactorAggregateError` with each one named ([util.py L95-L105, L131-L149](https://github.com/twisted/twisted/blob/6d7dfb06/src/twisted/trial/util.py#L95-L149)). `--unclean-warnings` turns it into a warning ([trial.py L219](https://github.com/twisted/twisted/blob/6d7dfb06/src/twisted/scripts/trial.py#L219)) | a logged error fails the test ([L241-L243](https://github.com/twisted/twisted/blob/6d7dfb06/src/twisted/trial/_asynctest.py#L241-L243)) |
| oxitest | cancelled after each `run`, with the warning `leaked N task(s) (cancelled)` ([_async_backend.py L179-L195](https://github.com/kalonji-tools/oxitest/blob/731c2b3f/python/oxitest/_bridge/_async_backend.py#L179-L195)) | judgement: unreported, since `all_tasks` leaves out a done task |

For the three ways of [What does purba do with a task that a test started and did not await?](https://github.com/kalonji-tools/purba/issues/693): no runner read here waits for a stray task, as a task group does. All seven cancel it. trial alone names each one on the test's line, and oxitest counts them in a warning. CPython warns that "the event loop only keeps weak references to tasks", so a stray task "may get garbage collected at any time" ([asyncio-task.rst L269-L274](https://github.com/python/cpython/blob/28de0e37/Doc/library/asyncio-task.rst?plain=1#L269-L274)).

### The undo of an async fixture

- **pytest-asyncio** registers a finalizer that resumes the generator in a new task ([L418-L435](https://github.com/pytest-dev/pytest-asyncio/blob/0c7805eb/pytest_asyncio/plugin.py#L418-L435)). It makes the runner fixture undo the async fixture before the loop closes ([L947-L951](https://github.com/pytest-dev/pytest-asyncio/blob/0c7805eb/pytest_asyncio/plugin.py#L947-L951)).
- **anyio** resumes the generator in the runner task, and raises `Async generator fixture did not stop` on a second `yield` ([L2519-L2527](https://github.com/agronholm/anyio/blob/0ddd02d6/src/anyio/_backends/_asyncio.py#L2519-L2527)).
- **pytest-trio** resumes each generator in its own task, after each user finished. It undoes independent fixtures concurrently ([reference.rst L217-L250](https://github.com/python-trio/pytest-trio/blob/250ec45f/docs/source/reference.rst?plain=1#L217-L250)). A crash can cancel the `yield` itself ([L109-L200](https://github.com/python-trio/pytest-trio/blob/250ec45f/docs/source/reference.rst?plain=1#L109-L200)).
- **`IsolatedAsyncioTestCase`** runs `asyncTearDown`, `tearDown`, then the cleanups in reverse. `enterAsyncContext` registers `__aexit__` as a cleanup, so the exit runs in a task other than the enter.
- **oxitest** drains sync and async undos in one reversed list, inside the test's coroutine ([ADR-0006 L204-L216](https://github.com/kalonji-tools/oxitest/blob/731c2b3f/docs/adr/0006-async-organizational-strategy.md?plain=1#L204-L216)).
- **A trap.** `asyncio.run` and `Runner.close` call `shutdown_asyncgens` ([runners.py L66-L81](https://github.com/python/cpython/blob/28de0e37/Lib/asyncio/runners.py#L66-L81)). A loop per phase therefore finalizes a fixture's generator before the test, and its undo never runs ([ADR-0006 L14](https://github.com/kalonji-tools/oxitest/blob/731c2b3f/docs/adr/0006-async-organizational-strategy.md?plain=1#L14)).

### The cost

| runner | defect or change | source |
|---|---|---|
| pytest-asyncio | 0.22.0 yanked for "fundamental issues" with its loop mark; 0.23.x tied a fixture's scope to its loop and "breaks some existing test suites" ([pytest-dev/pytest-asyncio#706](https://github.com/pytest-dev/pytest-asyncio/issues/706), 61 comments); fixed by `loop_scope` in 0.24.0 | [changelog.rst L245, L259, L335-L337](https://github.com/pytest-dev/pytest-asyncio/blob/0c7805eb/docs/reference/changelog.rst?plain=1#L245-L337) |
| pytest-asyncio | loops closed too early (0.23.3), a broken loop between scopes (0.25.1, pytest-dev/pytest-asyncio#950), a regression "Event loop is closed" (0.25.2→0.25.3, pytest-dev/pytest-asyncio#1040) | [L218-L228, L303](https://github.com/pytest-dev/pytest-asyncio/blob/0c7805eb/docs/reference/changelog.rst?plain=1#L218-L303) |
| pytest-asyncio | removed the `event_loop` fixture (1.0.0); deprecated `event_loop_policy` (1.4.0) and removed it (2.0.0a1); an async `@pytest.fixture` in strict mode becomes a `UsageError` (2.0.0a1, pytest-dev/pytest-asyncio#1202) | [L64, L179](https://github.com/pytest-dev/pytest-asyncio/blob/0c7805eb/docs/reference/changelog.rst?plain=1#L64-L179); [2.0.0a1 notes](https://github.com/pytest-dev/pytest-asyncio/releases/tag/v2.0.0a1) |
| pytest-asyncio | one task per phase: pytest-dev/pytest-asyncio#1191 open since 2025-08-16; its fix, pull request pytest-dev/pytest-asyncio#1193, is a draft that needs "some hacky hacks" | [pytest-dev/pytest-asyncio#1193](https://github.com/pytest-dev/pytest-asyncio/pull/1193) |
| anyio | one loop (2.0.0), one task per generator fixture (3.6.0), then all tests and fixtures in one task, "**BACKWARDS INCOMPATIBLE**" (4.0.0); `Runner is closed` (4.1.0); a cancel scope in a different task after `pytest.skip` (4.14.1) | [versionhistory.rst L312-L316, L872, L897-L898, L1044-L1046, L1513-L1514](https://github.com/agronholm/anyio/blob/0ddd02d6/docs/versionhistory.rst?plain=1#L312-L1514) |
| anyio | `anyio_backend` is module-scoped in the source since 4.0.0 ([L309](https://github.com/agronholm/anyio/blob/0ddd02d6/src/anyio/pytest_plugin.py#L309)); the docs still call it function-scoped ([testing.rst L51-L53, L135-L137](https://github.com/agronholm/anyio/blob/0ddd02d6/docs/testing.rst?plain=1#L51-L137)); no changelog line names the change | this survey |
| pytest-trio | no wider fixture ([python-trio/pytest-trio#89](https://github.com/python-trio/pytest-trio/issues/89), open since 2020); concurrent setup breaks the contextvar stack ([python-trio/pytest-trio#137](https://github.com/python-trio/pytest-trio/issues/137), open) | tracker |
| `IsolatedAsyncioTestCase` | 3.11 regressions [python/cpython#95736](https://github.com/python/cpython/issues/95736) and [python/cpython#101486](https://github.com/python/cpython/issues/101486); leaked tasks raised ([python/cpython#89074](https://github.com/python/cpython/issues/89074), fixed 2021) | tracker |
| pytest core | 8.4.0 warns when a sync test requests an async fixture (pytest-dev/pytest#10839, changelog L1326 at `083dabb1`). [pytest-dev/pytest#14015](https://github.com/pytest-dev/pytest/pull/14015) makes it a hard error; the compare API puts its merge `087ac045` in the 9.1.1 tag, and no changelog line names it | tracker |

Counts, from `gh issue list --state all --limit 3000` (issues only, no PRs), filtered by title with case-insensitive regexes, on 2026-12-25T01:22Z. A title count misses each defect whose title uses other words.

| tracker (issues) | regex on the title | matched (open) |
|---|---|---|
| pytest-asyncio (398) | `loop` | 129 (19) |
| pytest-asyncio | `loop is closed\|closed (event )?loop\|different (event )?loop\|wrong (event )?loop\|another (event )?loop\|attached to a different` | 35 (2) |
| pytest-asyncio | `scope` | 35 (7) |
| pytest-asyncio | `task\|contextvar\|context var\|cancel` | 25 (4) |
| anyio (520) | `pytest\|fixture\|test runner` | 39 (6) |
| pytest-trio (77) | `fixture\|scope` | 26 (14) |
| CPython, search API `repo:python/cpython is:issue IsolatedAsyncioTestCase in:title` | — | 20 (2) |

Django's Trac and Twisted's tracker are unsurveyed.

### oxitest's two amendments

oxitest's loop rule came first: one per-test loop across setup, body and undo, because `asyncio.run` per call finalizes the generator ([ADR-0006 L14](https://github.com/kalonji-tools/oxitest/blob/731c2b3f/docs/adr/0006-async-organizational-strategy.md?plain=1#L14), 2026-07-17, `23c2578a`). Amendments 1 and 2 correct the `strict` dial and the routes of the illegal cell. Amendments 3 and 4 are the two for the task and the undo, as [purba's record L19](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/a-design-in-depth-waits-for-what-it-assumes.md?plain=1#L19) cites.

| | Amendment 3 (2026-08-12) | Amendment 4 (2026-08-13) |
|---|---|---|
| lines | [L176-L218](https://github.com/kalonji-tools/oxitest/blob/731c2b3f/docs/adr/0006-async-organizational-strategy.md?plain=1#L176-L218) | [L220-L242](https://github.com/kalonji-tools/oxitest/blob/731c2b3f/docs/adr/0006-async-organizational-strategy.md?plain=1#L220-L242) |
| commits | `745d93ba` test, `13c19652` fix, `317e5f22` docs | `450d0857` sink, `84478579` fix, `1bbc4dc4` parallel test, `0dc24b4f` docs |
| defect | [kalonji-tools/oxitest#1740](https://github.com/kalonji-tools/oxitest/issues/1740): the `@oxi.arrange` route ran setup, body and undo in Task-4, Task-5 and Task-6, so an `anyio.CancelScope` raised and a `ContextVar` was lost. Each `run_until_complete` made a task | [kalonji-tools/oxitest#2093](https://github.com/kalonji-tools/oxitest/issues/2093): one fixture that two routes reached built twice. It began as option 1 of kalonji-tools/oxitest#1805, moved into kalonji-tools/oxitest#1740, and split out when its premise was falsified |
| change | "one loop is necessary and not sufficient". At `function` lifetime, setup, body and undo share one task on every route. `_async_test_core` advances the queued fixtures and drains them after the body, in one `session.run` ([_middleware.py L398, L496](https://github.com/kalonji-tools/oxitest/blob/731c2b3f/python/oxitest/_bridge/_middleware.py#L398-L496)). `module` lifetime and wider are exempt | the route that builds a fixture owns where its undo drains. `_advance_arranged` points the `ContextVar` `async_teardown_sink` at its step. The parameter route caches an awaited value through a wrapper coroutine |
| costs | a persistent runner task, as anyio uses, was rejected. A sync undo now runs inside the test's loop, so it cannot call `asyncio.run`. LIFO must hold across sync and async undos | a handle in place of a coroutine would hide the illegal cell from its guard. A double reverse tore a dependency down before its dependent |

Between the loop rule and these amendments, oxitest moved where async undos drain in code alone: kalonji-tools/oxitest#1777 (`16593dd9`) and kalonji-tools/oxitest#1839 (`2714227d`, `d6a866ef`). Matcher: 84 commit subjects at `731c2b3f` contain `async`, case-insensitive, and 12 of them start with `fix`.

### The fit with purba

1. **purba's fork runs the hooks of `os.register_at_fork`** ([fork.rs L27-L50](https://github.com/kalonji-tools/purba/blob/c1792f58/crates/execution/src/fork.rs#L27-L50)). So asyncio's own hook runs in each child: it forgets the current loop and the running loop ([events.py L873-L881](https://github.com/python/cpython/blob/28de0e37/Lib/asyncio/events.py#L873-L881), from [gh-66285](https://github.com/python/cpython/issues/66285)).
2. **A loop that the zygote holds.** The probe made a loop, started a task on it, left the task pending, and forked:

   | in the child | 3.13.13 | 3.14.4 and 3.14.7t |
   |---|---|---|
   | `asyncio._get_running_loop()` | `None` | `None` |
   | `asyncio.get_event_loop()` | a new loop, with a `DeprecationWarning` | `RuntimeError: There is no current event loop` |
   | the copied loop | not closed; `all_tasks` lists the task | not closed; `all_tasks` is empty |
   | its epoll descriptor | the same number and inode as the parent's | the same |
   | `asyncio.run` on a new loop | the zygote's task does not run | the same |
   | the child runs the copied loop | the zygote's task resumes in the child | the same |

   On 3.14 the copied task stays pending though `all_tasks` misses it; the cause is unprobed. So `Runner.close` would not cancel it (judgement).
3. **purba already keeps such a loop out of the zygote** (judgement, unprobed in purba). A new loop opens an `eventpoll` and two sockets (probe, 3.13.13 and 3.14.4). A load that leaves a new descriptor makes each test load its module ([the record L34](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L34)).
4. **A fork inside a running loop.** The probe forked inside a coroutine. In the child, `await asyncio.sleep(0.01)` raised `RuntimeError: no running event loop` on all three builds. purba forks at a case's first expectation, inside the test ([the record L43](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L43)). A loop opened after the case's first list of descriptors counts as new, so the case reads later expectations by replay ([the record L36, L42](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay.md?plain=1#L36-L42)). A loop opened before that list does not, and the forks then land inside the running loop (judgement). The design of execution picks one.
5. **One loop per case fits** (judgement). The process holds one case, and within one case fixtures calls each fixture once ([the record of a test's fixtures, L61](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/a-test-names-the-fixture-of-each-input.md?plain=1#L61)). A wider loop would live in the zygote, which point 2 rules out. So oxitest's wide-lifetime exemption never arises.
6. **One task, by one coroutine** (judgement). One `Runner.run` of a coroutine that builds the async fixtures, awaits the test and undoes in reverse holds both invariants. It is oxitest's shape after Amendment 3, and it needs no runner task. A stock's `async` method can join that coroutine. The costs carry over: a sync undo runs inside the loop, and sync and async undos need one LIFO list.
7. **The backend** (judgement). anyio's model is the only one read here that serves asyncio and trio with one task. `loop_factory` is the only stdlib knob that survives 3.16.
8. **[What does purba do with a task that a test started and did not await?](https://github.com/kalonji-tools/purba/issues/693).** The process exit already ends a stray task, and nothing reports it. The precedents are: cancel it (all seven), fail on its raise (anyio, pytest-trio), or name it (trial).

<details><summary>The probes, as run</summary>

Each script ran as `uv run --no-project --python 3.13 python -I <script>`, the same with `--python 3.14.4`, and as `mise exec python@3.14 -- python -I <script>`. The core of the fork probe:

```python
loop = asyncio.new_event_loop(); asyncio.set_event_loop(loop)
t = loop.create_task(zygote_task(), name="zygote-task")  # sleeps 0.05 s, then prints
loop.run_until_complete(asyncio.sleep(0))                 # start t, leave it pending
if os.fork() == 0:
    asyncio._get_running_loop(); asyncio.get_event_loop()
    asyncio.all_tasks(loop); os.fstat(loop._selector._selector.fileno()).st_ino
    asyncio.run(asyncio.sleep(0.1)); t.done()             # False
    loop.run_until_complete(asyncio.sleep(0.1)); t.done() # True: t ran in the child
```

The fork inside a loop: `asyncio.run(body())`, where `body` calls `os.fork()` and then `await asyncio.sleep(0.01)` in both processes. The pytest probe: one module for each plugin, with a yield fixture and a test that record `asyncio.current_task().get_name()` (trio: `trio.lowlevel.current_task().name`), a test that leaves `create_task(asyncio.sleep(10))` (trio: `nursery.start_soon`), and a test whose stray task raises `RuntimeError`. A fourth module marks `loop_scope="module"`, and its first test leaves a task that prints during the second. All ran as `python -I -m pytest -p no:cacheprovider -q -rA`. pytest-asyncio's stray task printed `CANCELLED` in its teardown; anyio's printed it in its call.

</details>

## Sources

- pytest-asyncio [`0c7805eb`](https://github.com/pytest-dev/pytest-asyncio/tree/0c7805eb) (v1.5.0): `plugin.py`, `docs/`, changelog; issues pytest-dev/pytest-asyncio#200, pytest-dev/pytest-asyncio#706, pytest-dev/pytest-asyncio#1191 and pytest-dev/pytest-asyncio#1202; pull request pytest-dev/pytest-asyncio#1193; v2.0.0a1 notes.
- anyio [`0ddd02d6`](https://github.com/agronholm/anyio/tree/0ddd02d6) (4.16.0): `pytest_plugin.py`, `_backends/_asyncio.py`, `docs/testing.rst`, `docs/versionhistory.rst`.
- pytest-trio [`250ec45f`](https://github.com/python-trio/pytest-trio/tree/250ec45f) (v0.8.0): `plugin.py`, `docs/source/reference.rst`; issues python-trio/pytest-trio#89 and python-trio/pytest-trio#137.
- CPython [`28de0e37`](https://github.com/python/cpython/tree/28de0e37) (v3.14.11): `Lib/unittest/async_case.py`, `Lib/asyncio/runners.py`, `Lib/asyncio/events.py`, `Doc/library/{unittest,asyncio-runner,asyncio-task,asyncio-policy}.rst`; commit `9523c0d8`; issues python/cpython#66285, python/cpython#89074, python/cpython#95736 and python/cpython#101486.
- Django [`839abf00`](https://github.com/django/django/tree/839abf00) (6.1.4) and asgiref [`27e20966`](https://github.com/django/asgiref/tree/27e20966) (3.14.0).
- Twisted [`6d7dfb06`](https://github.com/twisted/twisted/tree/6d7dfb06) (26.10.0): `trial/util.py`, `trial/_asynctest.py`, `scripts/trial.py`.
- pytest: changelog at `083dabb1`, pull request pytest-dev/pytest#14015.
- oxitest `731c2b3f`: ADR-0006, `use-async-tests.md`, `_async_backend.py`, `_middleware.py`, issues kalonji-tools/oxitest#1740 and kalonji-tools/oxitest#2093.
- purba `c1792f58`: the records and `fork.rs` linked above.

## Limits

- Probes ran on Linux only. macOS and Windows are unprobed.
- The pytest probe ran on 3.13.13 only. anyio's trio backend, Django, trial with the asyncio reactor, and uvloop are unprobed.
- No probe ran inside purba. Points 3 and 4 read purba's records, not its behaviour.
- The cause of the empty `all_tasks` on 3.14 is unprobed.
- Each count answers only its regex. It misses defects that a title words otherwise, and comments or PRs.
- Django's and Twisted's trackers are unsurveyed. Hypothesis, pytest-xdist and other plugins are out of scope.
