# purba runs inside the tester's interpreter

## Context and Problem Statement

Where purba ends depends on where CPython sits.
The scaffold took the shape of an extension module before any decision chose it.
A Rust host could start first and load the tester's interpreter, or ship an interpreter of its own.
Each arrangement decides which interpreter runs the tester's code.

| fact | source |
|---|---|
| on Linux and macOS, a Rust host built with PyO3 links the `libpython` of one version, such as `python3.12`, even with `abi3` | [PyO3 build configuration](https://github.com/PyO3/pyo3/blob/v0.29.3/pyo3-build-config/src/impl_.rs#L562-L577), [its Unix library name](https://github.com/PyO3/pyo3/blob/v0.29.3/pyo3-build-config/src/impl_.rs#L2446-L2475) |
| CPython finds a virtual environment from the path of its executable, through `pyvenv.cfg` | [CPython path configuration](https://github.com/python/cpython/blob/v3.15.0/Modules/getpath.py#L340-L380) |
| an interpreter skips a compiled module whose suffix names another version or threading variant | [issuecomment-6107174085.md L26, L50-L52](../evidence/purba-runs-inside-the-testers-interpreter/cpython-hosting-research/issuecomment-6107174085.md) |
| pip refuses an `abi3` wheel for a free-threaded interpreter | [issuecomment-6107327309.md L11, L13-L14](../evidence/purba-runs-inside-the-testers-interpreter/cpython-hosting-prototype/issuecomment-6107327309.md) |
| a Rust host ran the test in the tester's virtual environment only when a launcher found `libpython` and that environment came first on `PATH` | [issuecomment-6107327309.md L3](../evidence/purba-runs-inside-the-testers-interpreter/cpython-hosting-prototype/issuecomment-6107327309.md) |
| a Rust host built for 3.12, with a 3.14t environment first on `PATH`, ran the test on 3.12 and reported that environment's `python3` as `sys.executable` | [issuecomment-6107327309.md L20, L26](../evidence/purba-runs-inside-the-testers-interpreter/cpython-hosting-prototype/issuecomment-6107327309.md) |

## Considered Options

- **A Rust host that loads the tester's `libpython`.** The choice of interpreter becomes purba's work. A wrong choice reaches the tester as a test failure, or as a report of an interpreter that did not run the test.
- **A Rust host that ships its own CPython.** A compiled package in the tester's environment that is not `abi3` loads only when its version and threading variant match the bundled interpreter.

## Decision Outcome

**Reach:** `/LANDSCAPE.md` `/Cargo.toml` `/pyproject.toml` `.github/scripts/require-abi3.sh` `crates/**`

**Area:** design

**purba runs inside the tester's interpreter, as an extension module.**
The tester's CPython loads purba, so each test runs on the interpreter and the packages that the tester chose.
The test module does not follow the interpreter's `-O`, as [a test module keeps its asserts under -O, and a run under -O warns that no other assert runs](a-test-module-keeps-its-asserts-under-o.md#decision-outcome) says.
CPython is outside purba's boundary.
[The landscape](../../LANDSCAPE.md#the-context) draws each neighbour.

| neighbour | what crosses the boundary |
|---|---|
| [tester](../../CONTEXT.md#tester), a person or an agent | the tester runs purba, and purba returns a report as text and as data |
| [integrator](../../CONTEXT.md#integrator), such as CI or an IDE | the integrator runs purba, and purba returns an exit code and data |
| the tester's project | purba reads the tests as text, then imports the selected tests |
| CPython, the tester's interpreter | it loads purba as an extension module |

**What stays off the diagram:**

- **`conftest.py`.** purba does not read it, because a test names what affects it. [purba ranks an honest outcome first](purba-ranks-an-honest-outcome-first.md) rejects a pytest suite run unchanged.
- **pytest.** It runs the control run of a pinned suite. purba does not call it.
- **The packager.** It builds purba before purba runs. No data crosses while purba runs.
- **The library author.** It builds a library against the kit before purba runs. No data crosses while purba runs.
- **A plugin.** [purba's public surface starts empty and has no plugin API](purbas-public-surface-starts-empty-and-has-no-plugin-api.md#decision-outcome) refuses a plugin API.
- **How purba is developed.** The landscape draws the product.

**Downside:**

- **pip refuses the `abi3` wheel on a free-threaded interpreter.** A free-threaded interpreter needs a wheel of its own, as [purba supports a Python with two years left](purba-supports-a-python-with-two-years-left.md) states.
- **Selection starts after the interpreter starts.** purba reads the tests as text before any test import. It cannot read them before CPython starts.

## Confirmation

`.github/scripts/require-abi3.sh` refuses to upload a wheel unless its tag is `abi3` at the floor.
A Rust host builds a wheel with no `abi3` tag, so the upload refuses it.
No check reads the diagram, because [a standard a gate cannot decide does not become a gate](a-standard-a-gate-cannot-decide-does-not-become-a-gate.md).
The walking skeleton is the first to run one test through this boundary.

## Evidence

- **[cpython-hosting-research](../evidence/purba-runs-inside-the-testers-interpreter/cpython-hosting-research/).** The findings of the agent's research on [What does each way of hosting CPython give a Python test runner written in Rust, and what does it cost?](https://github.com/kalonji-tools/purba/issues/481), as they read on 2026-10-11. They compare an extension module with two Rust hosts: one loads the tester's `libpython`, and one ships its own CPython. They read most sources at a release tag, and ran some checks on CPython 3.12.14 and a free-threaded 3.14.7.
- **[cpython-hosting-prototype](../evidence/purba-runs-inside-the-testers-interpreter/cpython-hosting-prototype/).** The result of the agent's prototype on [Which way of hosting CPython holds up when purba runs one test in a tester's virtual environment?](https://github.com/kalonji-tools/purba/issues/482), as it read on 2026-10-11. It runs one test that imports numpy 2.5.4, through an extension module and through a Rust host that loads `libpython`. The interpreters are CPython 3.12.14, 3.11.16 and a free-threaded 3.14.7.
