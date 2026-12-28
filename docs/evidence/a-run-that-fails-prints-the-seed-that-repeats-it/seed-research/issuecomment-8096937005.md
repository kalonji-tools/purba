## Answer

Two Python tools seed the generators that a test draws from: pytest-randomly and Hypothesis. pytest-randomly resets `random`, numpy's legacy generator, Faker, factory_boy, model_bakery and Polyfactory before the setup, the call and the teardown of each test. Its seed is one number for each run plus a hash of the test's ID. So a run under the same seed draws the same values, on any worker. Hypothesis sets `random`, numpy's legacy generator and each registered generator to seed 0 in each example, and restores them after the test. It draws its own data from a new seed for each test, and the next run first replays each failure that it saved. unittest, nose2, pytest-xdist, Django and Twisted trial seed no generator of a test. Django and trial shuffle only the order. No runner seeds `numpy.random.default_rng()`, or a `random.Random()` that a module builds as it loads. For purba, a fork seeds `random` and Faker's shared generator again in the child. The child inherits every other generator as a copy of the zygote's. So a replay draws its case's values from each copy, and other values from `random`. A process cannot change its own hash seed. So purba can fix `PYTHONHASHSEED` for a run only if it starts an interpreter again.

Probes ran on Linux 7.3.9 on 2026-12-26, on uv CPython 3.12.15. Packages: numpy 2.5.5, Faker 40.83.0 (and 40.63.0 for one probe), factory_boy 3.3.3, model_bakery 1.26.0 with Django 6.1.4, Hypothesis 6.178.0, pytest 9.2.0, pytest-randomly 5.1.0, pytest-xdist 3.9.0. The fork probes call `os.fork`. purba's fork runs the same `PyOS_AfterFork_Child` hooks ([fork.rs L26-L28, L44](https://github.com/kalonji-tools/purba/blob/ed8820ae/crates/execution/src/fork.rs#L26-L44)). Each judgement of my own says "a judgement".

### Which generators each Python runner seeds, and when

| runner | generators it seeds | when |
|---|---|---|
| pytest-randomly 5.1.0 | `random` ([L161](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L161)). factory_boy, Faker's shared `Random`, model_bakery and Polyfactory get the same state ([L164-L177](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L164-L177)). numpy's legacy generator gets `np.random.seed(seed % 2**32)` ([L173-L174](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L173-L174)). Each `pytest_randomly.random_seeder` entry point gets the raw seed ([L179-L183](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L179-L183)). The `faker` fixture gets a `faker_seed` ([L298-L312](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L298-L312)). Only numpy's legacy state is reset ([README L63-L65](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/README.rst?plain=1#L63-L65)) | at the session's start ([L188-L190](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L188-L190)), before the shuffle ([L227-L228](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L227-L228)), and before each test's setup, call and teardown ([L198-L210](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L198-L210)) |
| Hypothesis 6.178.0 | `random` ([entropy.py L46-L48](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/internal/entropy.py#L46-L48)), numpy's legacy generator once numpy is imported ([L190-L194](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/internal/entropy.py#L190-L194)), and each generator passed to `register_random`. It seeds them "to zero and restoring the previous state after the test" ([L88-L92](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/internal/entropy.py#L88-L92)). Its own data comes from a separate `Random` for each test ([core.py L736-L761](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/core.py#L736-L761)) | before each example ([core.py L1204-L1211](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/core.py#L1204-L1211)). The states are saved before the test's examples and restored after them ([L1519-L1524](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/core.py#L1519-L1524); [changelog L487-L493](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/docs/changelog.rst?plain=1#L487-L493)) |
| Faker 40.83.0, its pytest plugin | the `faker` fixture's instance: `seed_instance(0)` unless a `faker_seed` fixture exists ([plugin.py L6, L23-L38](https://github.com/joke2k/faker/blob/v40.83.0/faker/contrib/pytest/plugin.py#L6-L38); [pytest-fixtures.rst L12-L13](https://github.com/joke2k/faker/blob/v40.83.0/docs/pytest-fixtures.rst?plain=1#L12-L13)) | before each test that asks for `faker` |
| pytest-random-order 1.2.0 | `random`, with the order's seed ([shuffler.py L41-L46](https://github.com/jbasko/pytest-random-order/blob/v1.2.0/random_order/shuffler.py#L41-L46)) | once, at collection ([plugin.py L66-L86](https://github.com/jbasko/pytest-random-order/blob/v1.2.0/random_order/plugin.py#L66-L86)) |
| CPython's regrtest, `python -m test` (3.13.13) | `random` ([setup.py L144](https://github.com/python/cpython/blob/v3.13.13/Lib/test/libregrtest/setup.py#L144)) | before each test file ([single.py L232, L246](https://github.com/python/cpython/blob/v3.13.13/Lib/test/libregrtest/single.py#L232-L246)). "By default we always set random seed, but do not randomize test order" ([cmdline.py L30-L34](https://github.com/python/cpython/blob/v3.13.13/Lib/test/libregrtest/cmdline.py#L30-L34)) |
| tox 4.71.1 | `PYTHONHASHSEED`, in the environment of each command it runs ([api.py L593-L595](https://github.com/tox-dev/tox/blob/4.71.1/src/tox/tox_env/python/api.py#L593-L595)) | each run |
| pytest-xdist 3.9.0 | none. A grep of its source for `seed`, `random` and `HASHSEED` finds no seeding | — |
| Django 6.1.4 | none. `--shuffle` orders tests by MD5 of the seed and the test's id ([runner.py L639-L687](https://github.com/django/django/blob/6.1.4/django/test/runner.py#L639-L687)) | — |
| Twisted trial 26.10.0 | none. `--random` shuffles with its own `random.Random()` ([trial.py L579-L583](https://github.com/twisted/twisted/blob/twisted-26.10.0/src/twisted/scripts/trial.py#L579-L583)) | — |
| `unittest` (CPython 3.12.15) | none. No file of [`Lib/unittest/*.py`](https://github.com/python/cpython/tree/v3.12.15/Lib/unittest) names `random` or `seed` (grep of 13 files) | — |
| nose2 0.16.0 | none. No module of [`nose2/`](https://github.com/nose-devs/nose2/tree/0.16.0/nose2) outside its tests names `random`, `seed` or `shuffle` (grep of 48 files) | — |

### Where the seed comes from, where it prints, and how a tester runs one test again

| runner | the seed comes from | it prints | to run one test again with the same values |
|---|---|---|---|
| pytest-randomly | `random.Random().getrandbits(32)` each run ([L73-L74](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L73-L74)), or `--randomly-seed=N`, or `last` from pytest's cache ([L128-L142](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L128-L142)). A test's seed adds `crc32` of its node ID, offset −1 for setup and +1 for teardown ([L200-L210](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L200-L210)) | `Using --randomly-seed=N` in the report header ([L193-L195](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L193-L195)) | `pytest --randomly-seed=1234 tests/module_that_failed/`, or `--randomly-seed=last` ([README L141-L157](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/README.rst?plain=1#L141-L157)) |
| Hypothesis | in order: `@seed(x)`; the hash of the test function under `derandomize`; `--hypothesis-seed`; else 128 bits from Hypothesis's own `Random()` ([core.py L736-L761](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/core.py#L736-L761)). `derandomize` is on by default on CI ([_settings.py L836](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/_settings.py#L825-L837)) | the falsifying example, and `@reproduce_failure(…)` when `print_blob` is on ([core.py L1717-L1724](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/core.py#L1717-L1724)). `@seed(N)` and `--hypothesis-seed=N` print only for a drawn seed, when the run did not fail normally or shrinking was slow ([L2378-L2401](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/core.py#L2378-L2401)) | rerun: the next run replays saved failures from `.hypothesis` before new cases ([replaying-failures.rst L24-L26](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/docs/tutorial/replaying-failures.rst?plain=1#L24-L26)). Or add `@reproduce_failure` or `@seed`. `--hypothesis-seed` turns the database off ([core.py L1503-L1507](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/core.py#L1503-L1507)) |
| Faker plugin | a fixed 0, or the tester's `faker_seed` fixture | nothing | the seed is fixed already |
| pytest-random-order | `random.randint(1, 1000000)`, or `--random-order-seed` ([plugin.py L32-L36](https://github.com/jbasko/pytest-random-order/blob/v1.2.0/random_order/plugin.py#L32-L36)) | `Using --random-order-seed=N` ([L58-L63](https://github.com/jbasko/pytest-random-order/blob/v1.2.0/random_order/plugin.py#L58-L63)) | the same seed and the same set of tests (a judgement: each test's draws follow the tests before it) |
| regrtest | `--randseed`, else `SOURCE_DATE_EPOCH`, else `random.getrandbits(32)` ([main.py L130-L144](https://github.com/python/cpython/blob/v3.13.13/Lib/test/libregrtest/main.py#L130-L144)) | `Using random seed: N` ([main.py L521](https://github.com/python/cpython/blob/v3.13.13/Lib/test/libregrtest/main.py#L521)) | `--randseed=N`. Added by [`libregrtest` should always set `random.seed`](https://github.com/python/cpython/issues/110171) (2023) |
| tox | `--hashseed`, else a `PYTHONHASHSEED` already set, else `random.randint(1, 4294967295)` ([parser.py L373-L379, L440-L448](https://github.com/tox-dev/tox/blob/4.71.1/src/tox/config/cli/parser.py#L373-L448)) | a grep of `src/tox` finds no line that logs it | `--hashseed=N` |
| Django `--shuffle` | `random.randint(0, 10**10 - 1)` when no seed is given ([runner.py L658-L666](https://github.com/django/django/blob/6.1.4/django/test/runner.py#L658-L666)) | `Using shuffle seed: N (generated)` before, `Used shuffle seed: …` after ([L909-L914](https://github.com/django/django/blob/6.1.4/django/test/runner.py#L909-L914), [L1060-L1064](https://github.com/django/django/blob/6.1.4/django/test/runner.py#L1060-L1064)) | `--shuffle N` repeats the order. A subset keeps its relative order ([django-admin.txt L1514-L1528](https://github.com/django/django/blob/6.1.4/docs/ref/django-admin.txt#L1514-L1528)) |
| trial `--random` / `-z` | the option; 0 takes the clock ([trial.py L405-L416](https://github.com/twisted/twisted/blob/twisted-26.10.0/src/twisted/scripts/trial.py#L405-L416)) | `Running tests shuffled with seed N` ([L583](https://github.com/twisted/twisted/blob/twisted-26.10.0/src/twisted/scripts/trial.py#L583)) | `--random N` repeats the order |

### How the seed meets the other parts of a runner

- **A shuffle.** pytest-randomly's seed for a test hangs on its node ID, not on its place in the order ([L200-L210](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L200-L210)). Its shuffle also hashes the seed and the node ID, so a subset keeps its order ([changelog L154-L156](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/CHANGELOG.rst?plain=1#L154-L156)). pytest-random-order seeds `random` once, before it shuffles ([shuffler.py L41-L46](https://github.com/jbasko/pytest-random-order/blob/v1.2.0/random_order/shuffler.py#L41-L46)). A judgement: there, a test's draws hang on each test that ran before it in the process.
- **Many workers.** pytest-randomly sends the main process's seed to each xdist worker ([L119-L126, L145-L151](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L119-L151)). In the probe, each test drew the same values with and without `-n 2`. xdist's workers are interpreters that execnet starts ([how-it-works.rst L11-L17](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/docs/how-it-works.rst?plain=1#L11-L17)). So each worker starts with its own hash seed. Collection must match on every worker, and a `set` in `parametrize` breaks that ([known-limitations.rst L6-L26](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/docs/known-limitations.rst?plain=1#L6-L26)).
- **A test that seeds a generator itself.** Under pytest-randomly, its seed holds until the next phase seeds again ([L198-L210](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L198-L210)). Under Hypothesis, the state is restored after the test ([entropy.py L234-L244](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/internal/entropy.py#L234-L244)). Hypothesis 6.24.4 took its own `Random`, so a suite that seeds `random` before each test no longer correlates its property tests ([changelog L7922-L7927](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/docs/changelog.rst?plain=1#L7922-L7927); [Use our own global Random instance instead of random](https://github.com/HypothesisWorks/hypothesis/issues/2135)).
- **A generator that a module builds as it loads.** No runner reaches it. pytest-randomly seeds five known libraries' generators by name ([L19-L70](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/src/pytest_randomly/__init__.py#L19-L70)). Its maintainer: "There can be may rng instances in user code and we don't know where they are to reset their seeds" ([Support numpy.random.default_rng](https://github.com/pytest-dev/pytest-randomly/issues/558)). Hypothesis asks the tester to `register_random` such a generator ([entropy.py L79-L92](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/internal/entropy.py#L79-L92)). In the probe, a module-level `random.Random()` and `default_rng()` drew other values in each run under one `--randomly-seed`.
- **Two seeding tools together.** In the probe, `--randomly-seed=1234` left Hypothesis's examples different in each run. `--hypothesis-seed=7` fixed them.

### What a run of the same test again draws, measured

`test_draw[1]` from the pytest probe, under pytest-randomly with `--randomly-seed=1234`:

| generator | run 1 | run 2 | run 3, `-n 2` (worker gw1) | without pytest-randomly |
|---|---|---|---|---|
| `random.random()` | 0.603251 | 0.603251 | 0.603251 | 0.392452 |
| `np.random.random()` (legacy) | 0.821678 | 0.821678 | 0.821678 | 0.443735 |
| `np.random.default_rng().random()` in the test | 0.260675 | 0.216703 | 0.787404 | 0.287104 |
| a `random.Random()` built at load | 0.708791 | 0.880141 | 0.325831 | 0.297810 |
| a `default_rng()` built at load | 0.831489 | 0.888716 | 0.997984 | 0.815929 |

`test_draw[2]` drew `random` 0.227407 in each seeded run, so two tests do not share values.

Inside one Hypothesis test, each of four examples drew 0.844422 from `random` and 0.548814 from numpy's legacy generator. Those are the first draws of `Random(0)` and `RandomState(0)`.

### Outside Python

| runner | option | printed line | what the seed covers |
|---|---|---|---|
| RSpec (rspec-core 3.13.2) | `--seed N`, the same as `--order rand:N` ([option_parser.rb L59-L70](https://github.com/rspec/rspec-core/blob/v3.13.2/lib/rspec/core/option_parser.rb#L59-L70)). The default seed is `rand(0xFFFF)` ([ordering.rb L149](https://github.com/rspec/rspec-core/blob/v3.13.2/lib/rspec/core/ordering.rb#L149)) | `Randomized with seed N` ([notifications.rb L280-L284](https://github.com/rspec/rspec-core/blob/v3.13.2/lib/rspec/core/notifications.rb#L280-L284)), at the start and at the end ([reporter.rb L92, L188](https://github.com/rspec/rspec-core/blob/v3.13.2/lib/rspec/core/reporter.rb#L92-L188)) | the order of groups and examples, by a Jenkins hash of seed and id ([ordering.rb L15-L30](https://github.com/rspec/rspec-core/blob/v3.13.2/lib/rspec/core/ordering.rb#L15-L30)). Ruby's `rand` only if the tester keeps `Kernel.srand config.seed`. The generated `spec_helper.rb` ships that line inside a `=begin`…`=end` comment ([spec_helper.rb L49, L92-L97](https://github.com/rspec/rspec-core/blob/v3.13.2/lib/rspec/core/project_initializer/spec/spec_helper.rb#L49-L97)) |
| Minitest 6.1.0 | `--seed N`, or the variable `SEED` ([minitest.rb L191-L193, L283-L287](https://github.com/minitest/minitest/blob/v6.1.0/lib/minitest.rb#L191-L287)); the seed is taken `% 0xFFFF` | `Run options: --seed N` ([L944](https://github.com/minitest/minitest/blob/v6.1.0/lib/minitest.rb#L944)) | Ruby's global `rand`: `srand` at the start of the run ([L322-L323](https://github.com/minitest/minitest/blob/v6.1.0/lib/minitest.rb#L322-L323)), and again before it shuffles each class's tests ([test.rb L116-L119](https://github.com/minitest/minitest/blob/v6.1.0/lib/minitest/test.rb#L116-L119)) |
| `go test` (go1.27.5) | `-shuffle off,on,N`. `on` takes the clock ([test.go L330-L335](https://github.com/golang/go/blob/go1.27.5/src/cmd/go/internal/test/test.go#L330-L335)) | `-test.shuffle N` ([testing.go L2585](https://github.com/golang/go/blob/go1.27.5/src/testing/testing.go#L2585)) | the order of top-level tests and benchmarks, with its own `rand.New` ([L2572-L2589](https://github.com/golang/go/blob/go1.27.5/src/testing/testing.go#L2572-L2589)). Not `math/rand` |
| Jest 30.5.2 | `--seed=N`, `--randomize`, `--showSeed` ([CLI.md L345-L349, L425-L437, L471-L475](https://github.com/jestjs/jest/blob/v30.5.2/docs/CLI.md?plain=1#L345-L475)) | `Seed: N` in the summary ([getSummary.ts L119-L125](https://github.com/jestjs/jest/blob/v30.5.2/packages/jest-reporters/src/getSummary.ts#L119-L125)) | under `--randomize`, the order inside each `describe` block ([run.ts L56-L66, L286-L291](https://github.com/jestjs/jest/blob/v30.5.2/packages/jest-circus/src/run.ts#L56-L291)). A test reads the seed with `jest.getSeed()`. The docs say the seed also orders the suites ([CLI.md L437](https://github.com/jestjs/jest/blob/v30.5.2/docs/CLI.md?plain=1#L437)). I found no use of it in the default sequencer, `runJest.ts` or `TestScheduler.ts` at v30.5.2 |
| Vitest 5.1.2 | `--sequence.shuffle`, `--sequence.seed=N` ([sequence.md L93-L99, L133-L139](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/config/sequence.md?plain=1#L93-L139)). The default seed is `Date.now()` ([resolveConfig.ts L870](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/node/config/resolveConfig.ts#L870)) | `Running tests with seed "N"`, only when it shuffles ([logger.ts L235-L238](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/node/logger.ts#L235-L238); [core.ts L759-L768](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/node/core.ts#L759-L768)) | the order of files and tests ([random.ts L1-L21](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/utils/src/random.ts#L1-L21)) |
| cargo-nextest 0.9.154 | none: no seed and no shuffle. Tests run sorted ([No way to affect the order in which test cases are run](https://github.com/nextest-rs/nextest/issues/1783)) | — | nothing. Each test runs in a process of its own ([why-process-per-test.md L8](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/design/why-process-per-test.md?plain=1#L8)). A judgement: so each test's generators start from new entropy |

Every runner outside Python that has a seed uses it for the order. In the source and docs read here, only Minitest also seeds the generator that a test draws from, by default. RSpec leaves that to one commented line.

### The cost

**Values that every test shares**

| runner | defect or complaint | source |
|---|---|---|
| pytest-randomly before 4.0.0 | every test got the same seed, so tests made the same "random" bucket names. The maintainer: "setting the global random seed is one of pytest-randomly's features" | [Random seed appears to also seed other random() calls](https://github.com/pytest-dev/pytest-randomly/issues/531) (2023) |
| pytest-randomly 4.0.0 | "Use a different random seed per test, based on the test ID" | [changelog L82-L87](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/CHANGELOG.rst?plain=1#L82-L87); [provide unique seed to each test](https://github.com/pytest-dev/pytest-randomly/issues/600) |
| pytest-randomly 1.1.0 | a setup and its test made "always the same object", fixed by the offsets | [changelog L323-L326](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/CHANGELOG.rst?plain=1#L323-L326) |
| Hypothesis | each example sets `random` to seed 0 (the probe above). 6.98.0 deprecated the global generator in a strategy, "because this makes test cases less diverse" | [changelog L5233-L5238](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/docs/changelog.rst?plain=1#L5233-L5238); [Warn if strategies depend on the `random` module without using `st.random_module()`](https://github.com/HypothesisWorks/hypothesis/issues/3810) |
| Hypothesis 4.14.4, 4.5.11 | `random_module` restored a deterministic state, so "subsequent tests [saw] the same random values across multiple test runs". Earlier, the body always ran "with a seed of zero" | [changelog L12458-L12467](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/docs/changelog.rst?plain=1#L12458-L12467), [L12897-L12902](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/docs/changelog.rst?plain=1#L12897-L12902) |
| Faker plugin | each test's `faker` gets seed 0 unless the tester sets `faker_seed` | [pytest-fixtures.rst L12-L13](https://github.com/joke2k/faker/blob/v40.83.0/docs/pytest-fixtures.rst?plain=1#L12-L13) |

**A seed that hides a fault**

| runner | defect or complaint | source |
|---|---|---|
| Hypothesis | `derandomize` is on by default on CI. Each CI run then tests "the same set of test cases until you update Hypothesis, Python, or the test function". A judgement: a fault that only new draws reach stays hidden on CI | [_settings.py L825-L837](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/_settings.py#L825-L837) |
| Hypothesis | an upgrade or an edit of the test can invalidate the saved failures | [replaying-failures.rst L77](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/docs/tutorial/replaying-failures.rst?plain=1#L77) |
| Faker plugin | a judgement: seed 0 in each test gives each run the same fake data, as `derandomize` does | as above |

**A generator that a plugin did not know**

| runner | defect or complaint | source |
|---|---|---|
| pytest-randomly | `default_rng()` cannot be reached. The issue closed with a docs edit that names the legacy state only | [Support numpy.random.default_rng](https://github.com/pytest-dev/pytest-randomly/issues/558) (2023, closed 2026-09-01) |
| pytest-randomly 4.0.0 | thinc's entry point got the raw per-test seed and passed it to `np.random.seed`, which refused it | [Reseed errors out with numpy legacy seeding](https://github.com/pytest-dev/pytest-randomly/issues/689) (2025); [pytest-randomly passes an unclamped seed to entry-point reseeders, breaking thinc](https://github.com/pytest-dev/pytest-randomly/issues/736) (2026, not planned) |
| pytest-randomly 3.4.1 | `ValueError: Seed must be between 0 and 2**32 - 1` from numpy | [changelog L209-L210](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/CHANGELOG.rst?plain=1#L209-L210) |
| Hypothesis | "Un-managed sources of randomness. This includes standard PRNGs" | [flaky.rst L29](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/docs/tutorial/flaky.rst?plain=1#L29); [Flaky tests caused by mishandling of global PRNG state](https://github.com/HypothesisWorks/hypothesis/issues/1266) (2018) |
| Hypothesis 3.82.4 | began to seed numpy's global state "to ensure that tests are reproducible" | [changelog L13578-L13587](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/docs/changelog.rst?plain=1#L13578-L13587) |
| numpy | every worker of a forked pool drew from the same legacy state. Closed with advice to use `Generator` or `spawn` | [Mac/Linux with multiprocessing, all workers are seeded the same random state](https://github.com/numpy/numpy/issues/14729) (2019) |
| Faker 40.64.0 | its shared `Random` is "created and seeded once, at import", so "every child of a fork-based pool replays the same sequence". Fixed by a fork hook on 2026-12-02 | [CHANGELOG.md L89-L91](https://github.com/joke2k/faker/blob/v40.83.0/CHANGELOG.md?plain=1#L89-L91); [Reseed the shared Random in forked child processes](https://github.com/joke2k/faker/pull/2578) |

**A seed that differs between workers**

| runner | defect or complaint | source |
|---|---|---|
| pytest-randomly 3.3.0 | "the default seed generated in workers could differ and collection would fail" | [changelog L231-L236](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/CHANGELOG.rst?plain=1#L231-L236) |
| pytest-randomly 5.1.0 | with `last` after `--cache-clear`, workers "could each pick a different seed" | [changelog L10-L11](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/CHANGELOG.rst?plain=1#L10-L11) |
| pytest-randomly | values drawn at import, in `parametrize`, differed between workers | [Unable to use random in pytest.mark.parametrize with xdist and randomly](https://github.com/pytest-dev/pytest-randomly/issues/75) (2017) |
| pytest-xdist | each worker drifts from the seeded order under `--dist=loadgroup`. Open since 2024 | [pytest-randomly seed is not respected when using loadgroup dist](https://github.com/pytest-dev/pytest-xdist/issues/1055) |
| pytest-xdist | a `set` in `parametrize` iterates in each worker's own order. The fix is `sorted(…)` | ["Different tests were collected between gw0 and gw1." when using Python 3](https://github.com/pytest-dev/pytest-xdist/issues/149) (2017) |
| pytest-randomly | the opposite wish: a different seed in each worker. The maintainer: it "goes out of its way to ensure each process gets the same seed, otherwise tests won't be reproducible" | [How to ensure each xdist process gets a different random seed reproducibly?](https://github.com/pytest-dev/pytest-randomly/issues/327) (2021) |

**A seed that changed between releases**

| runner | defect or complaint | source |
|---|---|---|
| pytest-randomly 4.0.0 | one seed gave new values and a new order: a seed for each test, and CRC32 in place of MD5 for the hash of a test's ID | [changelog L82-L89](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/CHANGELOG.rst?plain=1#L82-L89) |
| pytest-randomly 5.0.0 | "the same seed could yield different test orders in different environments"; "upgrading changes the test order for a given seed" | [changelog L27-L37](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/CHANGELOG.rst?plain=1#L27-L37); [Different test order](https://github.com/pytest-dev/pytest-randomly/issues/701) |
| pytest-randomly 3.10.0 | a new shuffle algorithm | [changelog L154-L156](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/CHANGELOG.rst?plain=1#L154-L156) |
| Hypothesis | `derandomize` changes its cases with each Hypothesis or Python update. 6.177.0 now warns that `--hypothesis-seed` does nothing under `derandomize` | [_settings.py L827-L829](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/src/hypothesis/_settings.py#L827-L829); [changelog L107-L114](https://github.com/HypothesisWorks/hypothesis/blob/v6.178.0/hypothesis/docs/changelog.rst?plain=1#L107-L114) |
| Faker 40.64.0 | changed what a fork draws (above). In the probe, 40.63.0 gave three forks 710720 each; 40.83.0 gave three values | probe |
| Faker 2.0.0 | "Only allow providers to use `OrderedDict` s, to avoid any more `PYTHONHASHSEED` problems" | [CHANGELOG.md L2150-L2151](https://github.com/joke2k/faker/blob/v40.83.0/CHANGELOG.md?plain=1#L2150-L2151) |

### The fit with purba

1. **purba forks the zygote from its own process** ([zygote.rs L217-L222](https://github.com/kalonji-tools/purba/blob/ed8820ae/crates/execution/src/zygote.rs#L217-L222)). Its fork runs the hooks of `os.register_at_fork` ([fork.rs L26-L28](https://github.com/kalonji-tools/purba/blob/ed8820ae/crates/execution/src/fork.rs#L26-L28)). So each hook below runs in the zygote, in each case, in each replay and in each reader.
2. **What a fork does to each generator.** The probe forked one parent three times. The parent stands for the zygote that loaded a module.

   | generator | in the child | 3 forks drew |
   |---|---|---|
   | `random`, the module's `_inst` | seeded again: CPython registers `_inst.seed` as a fork hook ([random.py L920, L991-L992](https://github.com/python/cpython/blob/v3.12.15/Lib/random.py#L991-L992)), since 3.7 ([`346cbd35`](https://github.com/python/cpython/commit/346cbd351e), bpo-16500) | 0.483723, 0.729936, 0.303723 |
   | a `random.Random()` built at load | a copy | 0.087541 three times |
   | numpy's legacy generator, built at import ([mtrand.pyx L4764](https://github.com/numpy/numpy/blob/v2.5.5/numpy/random/mtrand.pyx#L4764)) | a copy. The installed numpy 2.5.5, compiled files included, holds no `register_at_fork` | 0.541513 three times |
   | `np.random.default_rng()` called in the child | new: an unseeded `SeedSequence` takes `secrets.randbits` ([bit_generator.pyx L39, L313-L314](https://github.com/numpy/numpy/blob/v2.5.5/numpy/random/bit_generator.pyx#L313-L314)) | 0.542694, 0.985226, 0.822047 |
   | a `default_rng()` built at load | a copy | 0.779989 three times |
   | Faker's shared `Random` ([generator.py L13-L14](https://github.com/joke2k/faker/blob/v40.83.0/faker/generator.py#L13-L14)) | seeded again since 40.64.0, unless `Faker.seed(x)` fixed it ([generator.py L195-L208](https://github.com/joke2k/faker/blob/v40.83.0/faker/generator.py#L195-L208)) | 495570, 350502, 614145. After `Faker.seed(1234)`: 815965 three times |
   | a Faker instance after `seed_instance()` ([L69-L77](https://github.com/joke2k/faker/blob/v40.83.0/faker/generator.py#L69-L77)) | a copy | 127953 three times |
   | factory_boy's `randgen` ([random.py L5](https://github.com/FactoryBoy/factory_boy/blob/3.3.3/factory/random.py#L5)) | a copy | 0.420177 three times |
   | model_bakery's `baker_random` ([random_gen.py L32](https://github.com/model-bakers/model_bakery/blob/1.26.0/model_bakery/random_gen.py#L32)) | a copy | 0.586732 three times |
   | Hypothesis's own `Random` | built in the child, unless the parent ran a Hypothesis test before the fork. Then a copy | first three examples differed in each fork; after one test in the parent, all three forks drew `[0, 189031, 416885]` |
   | `hash()` of a `str` | the parent's seed | one value three times |
   | `uuid.uuid4()`, `os.urandom` | new | three values |

   A second run gave each copy another value. So a copy gives each case of one run the same values, and the next run others.
3. **What a replay draws.** A replay and its case are both forks of one zygote. So each copy gives the replay the values that its case drew, if the test draws in the same order (a judgement from the table). `random`, a `default_rng()` called in the test, Faker's shared `Random`, `uuid4` and `os.urandom` give the replay other values. A judgement: these are the sources of the `[readings-differ]` that the issue measured.
4. **A reader** forks from the case's process after the act. CPython's hook seeds `random` again in the reader too. A judgement: an expectation that draws from `random` reads a new value.
5. **Many workers.** [Does purba run the tests of a run on many workers?](https://github.com/kalonji-tools/purba/issues/1779) runs up to N cases of a module side by side. Each is a fork of one zygote. So the number of workers changes no copy (a judgement). pytest-randomly is the precedent for a value that does not hang on the worker: one seed from the main process, plus the test's ID.
6. **A seed that purba picks** (a judgement). A seed for each case from the run's seed and the case's name has pytest-randomly's shape. It would give a replay its case's `random` values. Since each case ends with its process, no state needs restoring, as Hypothesis must. It reaches no `default_rng()` that the test calls, and no `uuid4`. No runner read here seeds those. To reach numpy's legacy generator and each generator built at load, purba would have to name them, as pytest-randomly does. The record [A test with cases has no default and no duplicate case](https://github.com/kalonji-tools/purba/blob/ed8820ae/docs/decisions/a-test-with-cases-has-no-default-and-no-duplicate-case.md?plain=1#L81) already counts a downside that rests on the prototype runner, which "seeds each case from its name" (L81).
7. **`PYTHONHASHSEED`.** purba is an extension module behind the script `purba = "purba:_main"` ([pyproject.toml L35](https://github.com/kalonji-tools/purba/blob/ed8820ae/pyproject.toml#L35)). So the interpreter has started, and fixed its hash seed, before purba's code runs. CPython chooses the seed "at Python startup" ([init_config.rst L782-L793](https://github.com/python/cpython/blob/v3.12.15/Doc/c-api/init_config.rst?plain=1#L782-L793)). In the probe, setting `os.environ["PYTHONHASHSEED"]` changed nothing, and a fork kept the parent's hash. A started interpreter with `PYTHONHASHSEED=1234` gave the same hash twice. `os.execve` with `PYTHONHASHSEED=0` gave `sys.flags.hash_randomization == 0`. Under `-I` the variable did nothing, since `-I` and `-E` ignore every `PYTHON*` variable ([cmdline.rst L282-L285, L307-L315](https://github.com/python/cpython/blob/v3.12.15/Doc/using/cmdline.rst?plain=1#L282-L315)). An embedder sets `PyConfig.hash_seed` and `use_hash_seed` instead ([init_config.rst L782-L793](https://github.com/python/cpython/blob/v3.12.15/Doc/c-api/init_config.rst?plain=1#L782-L793)). So purba can fix it for a run only by starting its process again, or by starting a new interpreter for the zygote. tox shows the second shape: it draws a value for each run and sets it for each command that it starts ([api.py L593-L595](https://github.com/tox-dev/tox/blob/4.71.1/src/tox/tox_env/python/api.py#L593-L595)). pytest-randomly did not take the idea up. The issue's author wrote that setting it from inside the interpreter "requires a restart". The maintainer found that a re-exec "can break other stuff" ([Tie random seed to PYTHONHASHSEED](https://github.com/pytest-dev/pytest-randomly/issues/11), closed 2019). A judgement: within one run every case shares the hash seed, so it changes draws only between runs, through the order of a `set` of strings.

<details><summary>The probes, as run</summary>

The venv: `uv venv -p 3.12 venv`, then `uv pip install -p venv/bin/python numpy faker factory_boy model_bakery django hypothesis==6.178.0 pytest pytest-randomly pytest-xdist`. Python 3.12.15.

**The fork probe** (`python -I fork_probe.py`). The parent configures Django, imports numpy, Faker, `factory.random` and `model_bakery.random_gen`, and builds these as a module would load them:

```python
module_random = random.Random()
module_np_gen = np.random.default_rng()
fake_shared = Faker()              # draws from faker.generator.random
fake_own = Faker(); fake_own.seed_instance()
```

It then forks three children. Each draws once from each generator and sends the values back through a pipe. It repeats the forks after `Faker.seed(1234)`.

```
3.12.15 numpy 2.5.5 faker 40.83.0 factory_boy 3.3.3
## three forks of one parent, nothing seeded
random (module-level _inst)          differs              [0.483723, 0.729936, 0.303723]
random.Random() built at load        SAME in each child   [0.087541, 0.087541, 0.087541]
numpy legacy np.random.random()      SAME in each child   [0.541513, 0.541513, 0.541513]
np.random.default_rng() in child     differs              [0.542694, 0.985226, 0.822047]
default_rng() built at load          SAME in each child   [0.779989, 0.779989, 0.779989]
Faker() shared Random                differs              [495570, 350502, 614145]
Faker().seed_instance() at load      SAME in each child   [127953, 127953, 127953]
factory.random.randgen               SAME in each child   [0.420177, 0.420177, 0.420177]
model_bakery baker_random            SAME in each child   [0.586732, 0.586732, 0.586732]
hash('purba')                        SAME in each child   [3923542062644221161, 3923542062644221161, 3923542062644221161]
uuid.uuid4()                         differs              ['405e9481', '4f4130e8', '826220c1']

## after Faker.seed(1234) in the parent
random (module-level _inst)          differs              [0.128955, 0.983837, 0.57895]
random.Random() built at load        SAME in each child   [0.087541, 0.087541, 0.087541]
numpy legacy np.random.random()      SAME in each child   [0.541513, 0.541513, 0.541513]
np.random.default_rng() in child     differs              [0.350052, 0.897442, 0.773174]
default_rng() built at load          SAME in each child   [0.779989, 0.779989, 0.779989]
Faker() shared Random                SAME in each child   [815965, 815965, 815965]
Faker().seed_instance() at load      SAME in each child   [127953, 127953, 127953]
factory.random.randgen               SAME in each child   [0.420177, 0.420177, 0.420177]
model_bakery baker_random            SAME in each child   [0.586732, 0.586732, 0.586732]
hash('purba')                        SAME in each child   [3923542062644221161, 3923542062644221161, 3923542062644221161]
uuid.uuid4()                         differs              ['a003e92a', 'a564b5b4', '504be286']
```

A second run of the same script: `random.Random() built at load` gave 0.283179, numpy legacy 0.971046, `default_rng() built at load` 0.715448, each three times.

**Faker before and after its fork hook.** The parent builds `Faker()`, then three forks each print `fake.pyint(0, 10**6)`:

```
faker 40.63.0 Faker() shared Random in 3 forks: [710720, 710720, 710720]
faker 40.83.0 Faker() shared Random in 3 forks: [172386, 932710, 501555]
```

**The Hypothesis probe** (`python -I hyp_probe.py`, run twice). `first_examples()` runs a `@given(st.integers(0, 10**9))` test with `database=None, max_examples=5` and returns its first three examples. `body_draws()` runs a `@given(st.integers())` test whose body records `random.random()` and `np.random.random()`.

```
3.12.15 hypothesis 6.178.0 numpy 2.5.5
forks, parent never ran a Hypothesis test, first 3 examples: [[0, 171, 8779], [0, 435374, 62188], [0, 65536, 481]]
parent, own run, first 3 examples: [0, 3610, 1585]
forks, parent ran one Hypothesis test first, first 3 examples: [[0, 189031, 416885], [0, 189031, 416885], [0, 189031, 416885]]
Random(0).random() = 0.844422
(random, numpy legacy) inside each example of one test: [(0.844422, 0.548814), (0.844422, 0.548814), (0.844422, 0.548814), (0.844422, 0.548814)]
random.random() after the test, outside it: 0.790682
```

The second run gave other examples, and again one list for all three forks after the parent's own test.

**The pytest probe.** One module, `test_draws.py`, builds `R = random.Random()` and `G = np.random.default_rng()` as it loads. `test_draw[1]` and `test_draw[2]` print one draw from `random`, `np.random`, a new `default_rng()`, `R` and `G`.

```
$ python -I -m pytest -p no:cacheprovider -q -s --randomly-seed=1234 test_draws.py   # run 1
DRAW test_draw[2] random=0.227407 np_legacy=0.414784 default_rng()=0.680272 module_Random=0.581894 module_rng=0.520802
DRAW test_draw[1] random=0.603251 np_legacy=0.821678 default_rng()=0.260675 module_Random=0.708791 module_rng=0.831489
$ (the same)                                                                          # run 2
DRAW test_draw[2] random=0.227407 np_legacy=0.414784 default_rng()=0.112851 module_Random=0.119947 module_rng=0.659679
DRAW test_draw[1] random=0.603251 np_legacy=0.821678 default_rng()=0.216703 module_Random=0.880141 module_rng=0.888716
$ python -I -m pytest -p no:cacheprovider -q -n 2 --randomly-seed=1234 test_draws.py  # run 3, draws written to a file
DRAW gw1 test_draw[1] random=0.603251 np_legacy=0.821678 default_rng()=0.787404 module_Random=0.325831 module_rng=0.997984
DRAW gw0 test_draw[2] random=0.227407 np_legacy=0.414784 default_rng()=0.931766 module_Random=0.210071 module_rng=0.345454
$ python -I -m pytest -p no:cacheprovider -q -s -p no:randomly test_draws.py          # run 4
DRAW test_draw[1] random=0.392452 np_legacy=0.443735 default_rng()=0.287104 module_Random=0.297810 module_rng=0.815929
DRAW test_draw[2] random=0.517013 np_legacy=0.483841 default_rng()=0.303368 module_Random=0.334341 module_rng=0.652827
```

The header of a seeded run says `Using --randomly-seed=1234`.

**pytest-randomly with Hypothesis.** One `@given(st.integers(0, 10**9))` test with `max_examples=4`, and a second test that prints its examples. Order pinned with `--randomly-dont-reorganize`.

```
$ python -I -m pytest -p no:cacheprovider -q -s --randomly-seed=1234 --randomly-dont-reorganize test_hyp.py   # twice
EXAMPLES [0, 81227020, 35930, 1000000000]
EXAMPLES [0, 89241, 114241, 7479]
$ python -I -m pytest -p no:cacheprovider -q -s --randomly-dont-reorganize --hypothesis-seed=7 test_hyp.py     # twice
EXAMPLES [0, 20066, 1, 5107]
EXAMPLES [0, 20066, 1, 5107]
```

**The hash seed probe** (`env -u PYTHONHASHSEED python hashseed_probe.py`, without `-I`):

```python
os.environ["PYTHONHASHSEED"] = "0"; hash("purba")              # in-process
os.fork(); hash("purba")                                       # in the child
subprocess.run([sys.executable, "-c", CODE], env=...)           # unset, then 1234, twice each
subprocess.run([sys.executable, "-I", "-c", CODE], env=...)     # 1234 under -I
os.execve(sys.executable, [sys.executable, __file__, "re-exec"], {**os.environ, "PYTHONHASHSEED": "0"})
```

```
3.12.15
this process: 9083509891445182114 hash_randomization flag: 1
after os.environ['PYTHONHASHSEED'] = '0' in-process: 9083509891445182114
a fork of this process: 9083509891445182114
a started interpreter, no PYTHONHASHSEED, twice: 2145851601493154598 1 | -7426727086210295552 1
a started interpreter, PYTHONHASHSEED=1234, twice: 1100013709767434501 1 | 1100013709767434501 1
a started interpreter with -I, PYTHONHASHSEED=1234: -3940106038335728069 1
after os.execve with PYTHONHASHSEED=0: 5590182316777102727 0
```

</details>

## Sources

- pytest-randomly [`5.1.0`](https://github.com/pytest-dev/pytest-randomly/tree/5.1.0): `__init__.py`, `README.rst`, `CHANGELOG.rst`; its tracker.
- Hypothesis [`v6.178.0`](https://github.com/HypothesisWorks/hypothesis/tree/v6.178.0): `internal/entropy.py`, `core.py`, `_hypothesis_pytestplugin.py`, `_settings.py`, `docs/tutorial/{replaying-failures,flaky}.rst`, `docs/changelog.rst`; its tracker.
- pytest-xdist [`v3.9.0`](https://github.com/pytest-dev/pytest-xdist/tree/v3.9.0): source and `docs/`; its tracker.
- pytest-random-order [`v1.2.0`](https://github.com/jbasko/pytest-random-order/tree/v1.2.0); Faker [`v40.83.0`](https://github.com/joke2k/faker/tree/v40.83.0); factory_boy [`3.3.3`](https://github.com/FactoryBoy/factory_boy/tree/3.3.3); model_bakery [`1.26.0`](https://github.com/model-bakers/model_bakery/tree/1.26.0); numpy [`v2.5.5`](https://github.com/numpy/numpy/tree/v2.5.5) and its tracker.
- CPython [`v3.12.15`](https://github.com/python/cpython/tree/v3.12.15) (`Lib/random.py`, `Lib/unittest/`, `Doc/using/cmdline.rst`, `Doc/c-api/init_config.rst`) and [`v3.13.13`](https://github.com/python/cpython/tree/v3.13.13) (`Lib/test/libregrtest/`); commit `346cbd35`; its tracker.
- Django [`6.1.4`](https://github.com/django/django/tree/6.1.4); Twisted [`twisted-26.10.0`](https://github.com/twisted/twisted/tree/twisted-26.10.0); nose2 [`0.16.0`](https://github.com/nose-devs/nose2/tree/0.16.0); tox [`4.71.1`](https://github.com/tox-dev/tox/tree/4.71.1).
- rspec-core [`v3.13.2`](https://github.com/rspec/rspec-core/tree/v3.13.2); Minitest [`v6.1.0`](https://github.com/minitest/minitest/tree/v6.1.0); Go [`go1.27.5`](https://github.com/golang/go/tree/go1.27.5); Jest [`v30.5.2`](https://github.com/jestjs/jest/tree/v30.5.2); Vitest [`v5.1.2`](https://github.com/vitest-dev/vitest/tree/v5.1.2); cargo-nextest [`cargo-nextest-0.9.154`](https://github.com/nextest-rs/nextest/tree/cargo-nextest-0.9.154).
- purba [`ed8820ae`](https://github.com/kalonji-tools/purba/tree/ed8820ae): `fork.rs`, `zygote.rs`, `pyproject.toml`, the record linked above.

## Limits

- Probes ran on Linux and CPython 3.12.15 only. The free-threaded build, macOS and the `spawn` and `forkserver` start methods are unprobed.
- No probe ran inside purba. The fork probes use `os.fork`, which runs the same hooks as purba's fork.
- Polyfactory and the `pytest_randomly.random_seeder` entry points are read from source, unprobed.
- Hypothesis under pytest-xdist is unprobed. That each worker draws its own examples is read from `core.py` L756-L757.
- The non-Python runners are read from source and docs, unprobed. Jest's claim that the seed orders suites stays unconfirmed.
- Django's Trac and Twisted's tracker are unsurveyed. The tracker searches matched titles only, so a defect titled in other words is missed.
- "No runner seeds `default_rng()`" covers the runners and plugins read here, not every plugin on PyPI.
